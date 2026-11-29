//! The YAML tab: fetching a resource's manifest, editing it, and applying the
//! result with a server-side apply.

use super::*;

/// Which object a YAML response belongs to. Responses arrive on a shared
/// channel; one for an object the drawer no longer shows is dropped, so a slow
/// fetch for pod A cannot fill pod B's tab (and then be applied as A).
pub(crate) fn yaml_tag(selection: &Selection) -> String {
    format!(
        "{}/{}/{}",
        selection.kind.id, selection.namespace, selection.name
    )
}

impl App {
    pub(super) fn fetch_yaml(&mut self) {
        let Some(sel) = self.selection.as_ref() else {
            return;
        };
        let (kind, ns, name) = (sel.kind, sel.namespace.clone(), sel.name.clone());
        let tag = yaml_tag(sel);
        self.yaml = None;
        let (tx, rx) = mpsc::channel::<Result<String, String>>();
        let msg_tx = self.tx.clone();
        std::thread::spawn(move || {
            while let Ok(res) = rx.recv() {
                let _ = msg_tx.send(Msg::Yaml(tag.clone(), res));
            }
        });
        cluster::fetch_yaml(&self.rt, self.client.clone(), kind, ns, name, tx);
    }

    pub(super) fn on_yaml(&mut self, tag: String, result: Result<String, String>) {
        if self.selection.as_ref().map(yaml_tag) == Some(tag) {
            self.yaml = Some(result);
        }
    }

    // -----------------------------------------------------------------------
    // YAML editing (Vue's `useResourceYamlEditor`)
    // -----------------------------------------------------------------------

    /// Starts editing the YAML tab — the draft is seeded from what is shown.
    pub fn start_yaml_edit(&mut self) {
        if let Some(Ok(text)) = &self.yaml {
            self.yaml_draft = Some(text.clone());
            self.yaml_error = None;
        }
    }

    /// Leaves the editor, discarding the draft.
    pub fn cancel_yaml_edit(&mut self) {
        self.yaml_draft = None;
        self.yaml_review = false;
        self.yaml_applying = false;
        self.yaml_error = None;
    }

    /// `hasYamlChanges` — "Review & Apply" stays disabled until the draft differs.
    pub fn yaml_changed(&self) -> bool {
        matches!((&self.yaml, &self.yaml_draft), (Some(Ok(shown)), Some(draft)) if shown != draft)
    }

    /// Server-side applies the draft to the selected object; the outcome
    /// arrives as `Msg::YamlApplied`.
    pub fn apply_yaml(&mut self, force: bool) {
        let (Some(Ok(_)), Some(draft), Some(selection)) =
            (&self.yaml, &self.yaml_draft, &self.selection)
        else {
            return;
        };
        let (kind, draft) = (selection.kind, draft.clone());
        let (ns, name) = (selection.namespace.clone(), selection.name.clone());
        let tag = yaml_tag(selection);
        self.yaml_applying = true;
        self.yaml_error = None;

        let (tx, rx) = mpsc::channel::<Result<String, String>>();
        let msg_tx = self.tx.clone();
        std::thread::spawn(move || {
            while let Ok(res) = rx.recv() {
                let _ = msg_tx.send(Msg::YamlApplied(tag.clone(), res));
            }
        });
        cluster::apply_yaml(
            &self.rt,
            self.client.clone(),
            kind,
            ns,
            name,
            draft,
            force,
            tx,
        );
    }

    pub(super) fn on_yaml_applied(&mut self, tag: String, result: Result<String, String>) {
        let current = self.selection.as_ref().map(yaml_tag) == Some(tag);
        if !current {
            // the drawer moved on; the outcome still deserves a word
            match result {
                Ok(message) => self.flash_status(message),
                Err(error) => self.flash_status(format!("apply failed: {error}")),
            }
            return;
        }
        self.yaml_applying = false;
        match result {
            Ok(message) => {
                // Show what the server now holds, not the draft: it has a new
                // resourceVersion and any defaults the apiserver filled in.
                self.yaml_draft = None;
                self.yaml_review = false;
                self.fetch_yaml();
                self.flash_status(message);
            }
            Err(error) => self.yaml_error = Some(error),
        }
    }
}
