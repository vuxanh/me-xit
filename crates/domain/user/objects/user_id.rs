use uuid::Uuid;

#[derive(Debug, Clone, Copy)]
pub struct UserID {
    inner: Uuid,
}

impl UserID {
    pub fn new() -> Self {
        Self {
            inner: Uuid::new_v4(),
        }
    }

    pub fn as_uuid(&self) -> Uuid {
        self.inner
    }
}

impl From<Uuid> for UserID {
    fn from(inner: Uuid) -> Self {
        Self { inner }
    }
}
