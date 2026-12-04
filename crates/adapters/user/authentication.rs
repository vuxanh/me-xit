use async_trait::async_trait;
use chrono::Utc;
use uuid::Uuid;

use domain::User;

use ports::{
    Authenticator, BlacklistCachedPort, GetJtiExistsQuery, HasherPort, LoginCommand, LoginResponse,
    LogoutCommand, RegisterCommand, Repository, TokenPort, UpdateProfileCommand, UserInfoQuery,
    ValidateQuery, ValidateResponse,
};

use error::{UserError, UserResult};

const JWT_TTL: i64 = 30 * 60; // in seconds

#[derive(Debug)]
pub struct AuthenticationService {
    repo: Box<dyn Repository>,
    blacklist_repo: Box<dyn BlacklistCachedPort>,
    tokenizer: Box<dyn TokenPort>,
    hasher: Box<dyn HasherPort>,
}

impl AuthenticationService {
    pub fn new<R, B, T, H>(repo: R, blacklist_repo: B, tokenizer: T, hasher: H) -> Self
    where
        R: Repository + 'static,
        B: BlacklistCachedPort + 'static,
        T: TokenPort + 'static,
        H: HasherPort + 'static,
    {
        Self {
            repo: Box::new(repo),
            blacklist_repo: Box::new(blacklist_repo),
            tokenizer: Box::new(tokenizer),
            hasher: Box::new(hasher),
        }
    }

    pub fn tokenizer(&self) -> &Box<dyn TokenPort> {
        &self.tokenizer
    }

    async fn jti_exists_in_cache(&self, jti: &str) -> UserResult<bool> {
        let exist = self
            .blacklist_repo
            .exist(&GetJtiExistsQuery {
                jti: jti.to_owned(),
            })
            .await?;

        Ok(exist)
    }
}

#[async_trait]
impl Authenticator for AuthenticationService {
    async fn handle_register(&self, command: &RegisterCommand) -> UserResult<()> {
        let RegisterCommand { username, password } = command;

        let password_hash = self.hasher.hash(password)?;

        let user = User::builder()
            .id(Uuid::new_v4())
            .username(username)?
            .password_hash(password_hash)
            .created_at(Utc::now())
            .build();

        self.repo.register(&user.try_into()?).await?;

        Ok(())
    }

    async fn handle_login(&self, command: &LoginCommand) -> UserResult<LoginResponse> {
        let LoginCommand { username, password } = command;

        let user = self
            .repo
            .get_user_password_by_username(&UserInfoQuery {
                username: username.to_owned(),
            })
            .await?;

        if !self.hasher.verify(password, &user.password_hash)? {
            return Err(UserError::InvalidCredentials("wrong password".to_string()));
        }

        let jti = &Uuid::new_v4().to_string();

        let token = self.tokenizer.generate_token(username, jti, JWT_TTL)?;

        Ok(LoginResponse {
            token,
            ttl: JWT_TTL,
        })
    }

    async fn handle_validate(&self, query: &ValidateQuery) -> UserResult<ValidateResponse> {
        let claim = query.claim.clone();

        if self.jti_exists_in_cache(&claim.jti).await? {
            return Err(UserError::InvalidToken("Token not verified".to_string()));
        }

        Ok(ValidateResponse {
            username: claim.username,
            role: claim.role,
        })
    }

    async fn handle_logout(&self, command: &LogoutCommand) -> UserResult<()> {
        let LogoutCommand { claim } = command;

        self.blacklist_repo.add(&claim.jti, claim.exp).await
    }

    async fn handle_update_profile(&self, command: &UpdateProfileCommand) -> UserResult<()> {
        let UpdateProfileCommand {
            username,
            display_name,
            image_url,
            jti,
        } = command;

        if self.jti_exists_in_cache(jti).await? {
            return Err(UserError::InvalidToken("Token not verified".to_string()));
        }

        let user = self
            .repo
            .get_user_by_username(&UserInfoQuery {
                username: username.to_owned(),
            })
            .await?;

        Ok(())
    }
}
