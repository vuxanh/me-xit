use chrono::{DateTime, Utc};

use crate::user::{avatar::Avatar, dipslay_name::DisplayName, user_id::UserID, username::Username};

pub enum UserEvent {
    Registered(UserRegistered),
    DisplayNameChanged(UserDisplayNameChanged),
    AvatarChanged(UserAvatarChanged),
}

pub struct UserRegistered {
    pub id: UserID,
    pub username: Username,
    pub created_at: DateTime<Utc>,
}

pub struct UserDisplayNameChanged {
    pub id: UserID,
    pub old: Option<DisplayName>,
    pub new: Option<DisplayName>,
    pub changed_at: DateTime<Utc>,
}

pub struct UserAvatarChanged {
    pub id: UserID,
    pub old: Option<Avatar>,
    pub new: Option<Avatar>,
    pub changed_at: DateTime<Utc>,
}
