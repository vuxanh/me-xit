use chrono::{DateTime, Utc};

use crate::user::{
    UserDomainError, UserDomainResult,
    image::{Image, MimeType},
};

#[derive(Debug, Clone)]
pub struct Avatar {
    inner: Image,
    updated_at: DateTime<Utc>,
}

impl Avatar {
    pub fn new(inner: Image, updated_at: DateTime<Utc>) -> UserDomainResult<Self> {
        let size = inner.size();
        if size.width() < 128 || size.width() > 256 {
            return Err(UserDomainError::AvatarWrongSize);
        }

        if size.height() < 128 || size.height() > 256 {
            return Err(UserDomainError::AvatarWrongSize);
        }

        let ratio = size.width() / size.height();

        if ratio != 1 {
            return Err(UserDomainError::AvatarWrongSize);
        }

        if !matches!(
            inner.mime_type(),
            MimeType::Png | MimeType::Jpeg | MimeType::Webp
        ) {
            return Err(UserDomainError::AvatarWrongMimeType);
        }

        Ok(Self { inner, updated_at })
    }
}
