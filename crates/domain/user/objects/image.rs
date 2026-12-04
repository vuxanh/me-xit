use core::fmt;

use macros::Getters;
use uuid::Uuid;

#[derive(Debug, Clone, Getters)]
pub struct Image {
    id: Uuid,
    url: String,
    mime_type: MimeType,
    file_size_bytes: i64,
    size: Size,
}

impl Image {
    pub fn new(id: Uuid, url: &str, mime_type: MimeType, file_size_bytes: i64, size: Size) -> Self {
        Self {
            id,
            url: url.to_string(),
            mime_type: mime_type,
            file_size_bytes,
            size,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MimeType {
    Jpeg,
    Png,
    Webp,
    Gif,
}

impl MimeType {
    pub fn as_str(&self) -> &'static str {
        match self {
            MimeType::Jpeg => "image/jpeg",
            MimeType::Png => "image/png",
            MimeType::Webp => "image/webp",
            MimeType::Gif => "image/gif",
        }
    }

    pub fn extension(&self) -> &'static str {
        match self {
            MimeType::Jpeg => "jpeg",
            MimeType::Png => "png",
            MimeType::Webp => "webp",
            MimeType::Gif => "gif",
        }
    }
}

impl fmt::Display for MimeType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, Getters)]
pub struct Size {
    width: i32,
    height: i32,
}

impl Size {
    pub fn new(width: i32, height: i32) -> Self {
        Self { width, height }
    }
}
