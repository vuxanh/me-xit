use async_trait::async_trait;
use domain::{Registration, User, UserDomainError, UserID, Username};

use crate::{
    cqrs::{Command, CommandHandler},
    ports::clock::Clock,
    user::{
        error::UserApplicationError,
        unit_of_work::{UserTransaction, UserUnitOfWork},
    },
};

pub struct RegisterUser {
    pub username: String,
    pub password: String,
}

pub struct RegisterUserResult {
    pub user_id: UserID,
}

impl Command for RegisterUser {
    type Output = RegisterUserResult;
}

pub struct RegisterUserHandler<U, C>
where
    U: UserUnitOfWork,
    C: Clock,
{
    uow: U,
    clock: C,
}

#[async_trait]
impl<U, C> CommandHandler<RegisterUser> for RegisterUserHandler<U, C>
where
    U: UserUnitOfWork,
    C: Clock,
{
    type Error = UserApplicationError;

    async fn handle(
        &self,
        command: RegisterUser,
    ) -> Result<RegisterUserResult, UserApplicationError> {
        let RegisterUser { username, password } = command;

        let username = Username::new(&username)?;
        let id = UserID::new();
        let now = self.clock.now();

        let (user, events) = User::register(Registration {
            id,
            username: todo!(),
            password_hash: todo!(),
            created_at: todo!(),
        })?;

        self.uow
            .run(|tx| {
                Box::pin(async move {
                    let user_id = tx.repo().register(user, now).await?;

                    Ok(())
                })
            })
            .await;

        Ok(())
    }
}
