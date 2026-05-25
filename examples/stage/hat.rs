#[derive(Debug, Clone, Default)]
#[allow(dead_code)]
pub struct Hat {
    id: Option<usize>,
    content: serde_json::Value,
}

impl Hat {
    #[must_use]
    pub fn fill(content: serde_json::Value) -> Self {
        let id = None;
        Self { id, content }
    }
}

#[derive(Debug, Clone)]
pub struct HatRack;

impl HatRack {
    #[must_use]
    pub fn fill(id: usize, content: serde_json::Value) -> Hat {
        let id = Some(id);
        Hat { id, content }
    }
}
