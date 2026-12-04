use async_trait::async_trait;
use sqlx::{
    PgPool, Row,
    postgres::{PgPoolOptions, PgRow},
};

use crate::user::queries::{
    CREATE_IMAGE, CREATE_USER, SELECT_USER_PROFILE_BY_USERNAME, UPDATE_USER_BY_ID,
};

use super::queries::SELECT_USER_PASSWORD_BY_USERNAME;
use error::{UserError, UserResult};
use ports::{
    RegisterUserCommand, Repository, UpdateProfileCommand, UploadImageCommand, UserInfoQuery,
    UserPasswordView, UserProfileView,
};

#[derive(Debug)]
pub struct PgRepository {
    pool: PgPool,
}

impl PgRepository {
    pub async fn new(database_url: &str, max_connection: u32) -> UserResult<Self> {
        let pool = PgPoolOptions::new()
            .max_connections(max_connection)
            .connect(&database_url)
            .await
            .map_err(map_db_err)?;

        Ok(Self { pool })
    }
}

#[async_trait]
impl Repository for PgRepository {
    async fn register(&self, command: &RegisterUserCommand) -> UserResult<()> {
        let RegisterUserCommand {
            id,
            username,
            password_hash,
            created_at,
        } = command;

        sqlx::query(CREATE_USER)
            .bind(id)
            .bind(username)
            .bind(password_hash)
            .bind(created_at)
            .execute(&self.pool)
            .await
            .map_err(map_db_err)?;

        Ok(())
    }

    async fn get_user_password_by_username(
        &self,
        query: &UserInfoQuery,
    ) -> UserResult<UserPasswordView> {
        let UserInfoQuery { username } = query;
        let password = sqlx::query(SELECT_USER_PASSWORD_BY_USERNAME)
            .bind(username)
            .map(|row: PgRow| UserPasswordView {
                password_hash: row.get("password_hash"),
            })
            .fetch_one(&self.pool)
            .await
            .map_err(map_db_err)?;

        Ok(password)
    }

    async fn get_user_by_username(&self, query: &UserInfoQuery) -> UserResult<UserProfileView> {
        let UserInfoQuery { username } = query;

        let user = sqlx::query(SELECT_USER_PROFILE_BY_USERNAME)
            .bind(username)
            .map(|row: PgRow| UserProfileView {
                id: row.get("id"),
                username: row.get("username"),
                display_name: row.get("display_name"),
                avatar: row.get("avatar"),
            })
            .fetch_one(&self.pool)
            .await
            .map_err(map_db_err)?;

        Ok(user)
    }

    async fn update_user(&self, command: &UpdateProfileCommand) -> UserResult<()> {
        let UpdateProfileCommand {
            id,
            display_name,
            avatar_id,
        } = command;

        sqlx::query(UPDATE_USER_BY_ID)
            .bind(id)
            .bind(display_name)
            .bind(avatar_id)
            .execute(&self.pool)
            .await
            .map_err(map_db_err)?;

        Ok(())
    }

    async fn upload_image(&self, command: &UploadImageCommand) -> UserResult<()> {
        let UploadImageCommand {
            id,
            uploaded_by,
            object_key,
            mime_type,
            file_size_bytes,
            width,
            height,
            purpose,
        } = command;

        sqlx::query(CREATE_IMAGE)
            .bind(id)
            .bind(uploaded_by)
            .bind(object_key)
            .bind(mime_type)
            .bind(file_size_bytes)
            .bind(width)
            .bind(height)
            .bind(purpose)
            .execute(&self.pool)
            .await
            .map_err(map_db_err);

        Ok(())
    }
}

fn map_db_err(e: sqlx::error::Error) -> UserError {
    if e.as_database_error()
        .map(|e| e.is_unique_violation())
        .unwrap_or(false)
    {
        return UserError::AlreadyExists;
    }

    UserError::DatabaseError(Box::new(e))
}
