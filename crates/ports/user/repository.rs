use async_trait::async_trait;

use domain::{Image, User};
use error::UserResult;
use mockall::automock;
use std::fmt::Debug;

#[automock]
#[async_trait]
pub trait Repository: Send + Sync + Debug {
    async fn get_user_password_by_username(&self, username: &str) -> UserResult<String>;
    async fn register(&self, user: User) -> UserResult<()>;
    async fn get_user_by_username(&self, username: &str) -> UserResult<User>;
    async fn update_user(&self, user: User) -> UserResult<()>;
    async fn upload_image(&self, image: Image) -> UserResult<()>;
}
