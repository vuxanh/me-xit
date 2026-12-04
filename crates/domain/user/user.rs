use chrono::{DateTime, Utc};
use macros::Getters;

use crate::user::{
    UserDomainResult,
    avatar::Avatar,
    dipslay_name::DisplayName,
    events::{UserAvatarChanged, UserDisplayNameChanged, UserEvent, UserRegistered},
    password_hash::PasswordHash,
    user_id::UserID,
    username::Username,
};

#[derive(Debug, Getters)]

pub struct User {
    id: UserID,
    username: Username,
    password_hash: PasswordHash,
    created_at: DateTime<Utc>,
    display_name: Option<DisplayName>,
    avatar: Option<Avatar>,
}

pub struct Registration {
    pub id: UserID,
    pub username: Username,
    pub password_hash: PasswordHash,
    pub created_at: DateTime<Utc>,
}

impl User {
    pub fn register(registration: Registration) -> UserDomainResult<(User, Vec<UserEvent>)> {
        let user = Self {
            id: registration.id,
            username: registration.username.clone(),
            password_hash: registration.password_hash,
            created_at: registration.created_at,
            avatar: None,
            display_name: None,
        };

        let events = vec![UserEvent::Registered(UserRegistered {
            id: registration.id,
            username: registration.username.clone(),
            created_at: registration.created_at,
        })];

        Ok((user, events))
    }

    pub fn change_display_name(
        &mut self,
        new: DisplayName,
        now: DateTime<Utc>,
    ) -> UserDomainResult<Vec<UserEvent>> {
        let old = std::mem::replace(&mut self.display_name, Some(new.clone()));

        Ok(vec![UserEvent::DisplayNameChanged(
            UserDisplayNameChanged {
                id: *self.id(),
                old: old,
                new: Some(new),
                changed_at: now,
            },
        )])
    }

    pub fn change_avatar(
        &mut self,
        new: Avatar,
        now: DateTime<Utc>,
    ) -> UserDomainResult<Vec<UserEvent>> {
        let old = std::mem::replace(&mut self.avatar, Some(new.clone()));

        Ok(vec![UserEvent::AvatarChanged(UserAvatarChanged {
            id: *self.id(),
            old: old,
            new: Some(new),
            changed_at: now,
        })])
    }
}
