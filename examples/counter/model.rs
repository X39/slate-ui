#[derive(Clone, Copy, Default)]
pub struct Counter {
    pub value: i32,
}

impl Counter {
    pub fn increment(&mut self) {
        self.value = self.value.saturating_add(1);
    }
}
