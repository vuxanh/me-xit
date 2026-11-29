use actix_web::{
    HttpResponse, Responder,
    cookie::{Cookie, SameSite, time::Duration},
    error::JsonPayloadError,
    get,
    http::StatusCode,
    post,
    web::{self, ServiceConfig},
};
use macros::Getters;
use serde::{Deserialize, Serialize};

use error::{UserError, UserResult};
use ports::{
    Authenticator, BlacklistCachedPort, Claim, HasherPort, LoginCommand, LoginResponse,
    LogoutCommand, RegisterCommand, Repository, TokenPort, ValidateQuery,
};

use crate::user::authentication::AuthenticationService;

use super::{
    blacklist::RedisBlacklistCachedRepository, hasher::ArgonHasher, repository::PgRepository,
    tokenizer::JsonWebTokenizer,
};

#[derive(Debug)]
pub struct UserAppState {
    authentication_service: AuthenticationService,
}

impl UserAppState {
    pub fn tokenizer(&self) -> &Box<dyn TokenPort> {
        self.authentication_service.tokenizer()
    }
}

#[derive(Debug, Serialize)]
struct ResponseJson {
    code: u16,
    message: String,
}

#[derive(Debug, Deserialize)]
struct RegisterRequest {
    username: String,
    password: String,
}

#[post("/register")]
async fn handle_register(
    body: web::Json<RegisterRequest>,
    state: web::Data<UserAppState>,
) -> impl Responder {
    let result = state
        .authentication_service
        .handle_register(&RegisterCommand {
            username: body.username.to_string(),
            password: body.password.to_string(),
        })
        .await;

    match result {
        Ok(_) => HttpResponse::Ok().json(ResponseJson {
            code: StatusCode::OK.as_u16(),
            message: "Login success".to_string(),
        }),
        Err(e) => map_response_err(e),
    }
}

#[derive(Debug, Deserialize)]
struct LoginRequestJson {
    username: String,
    password: String,
}

#[derive(Debug, Serialize)]
struct LoginResponseJson {
    code: u16,
    message: String,
    username: String,
}

#[post("/login")]
async fn handle_login(
    body: web::Json<LoginRequestJson>,
    state: web::Data<UserAppState>,
) -> impl Responder {
    let result = state
        .authentication_service
        .handle_login(&LoginCommand {
            username: body.username.to_string(),
            password: body.password.to_string(),
        })
        .await;

    match result {
        Ok(LoginResponse { token, ttl }) => {
            let auth_cookie = Cookie::build("__Host-auth", token)
                .secure(true)
                .http_only(true)
                .path("/")
                .same_site(SameSite::Strict)
                .max_age(Duration::seconds(ttl))
                .finish();
            HttpResponse::Ok()
                .cookie(auth_cookie)
                .json(LoginResponseJson {
                    code: StatusCode::OK.as_u16(),
                    message: "Login success".to_string(),
                    username: body.username.to_string(),
                })
        }
        Err(e) => map_response_err(e),
    }
}

#[post("/logout")]
async fn handle_logout(
    req_ext: Option<web::ReqData<Claim>>,
    state: web::Data<UserAppState>,
) -> impl Responder {
    let claim = match req_ext {
        Some(req) => req.into_inner(),
        None => {
            return map_response_err(UserError::InvalidCredentials("Invalid claim".to_string()));
        }
    };

    let result = state
        .authentication_service
        .handle_logout(&LogoutCommand { claim })
        .await;

    match result {
        Ok(_) => HttpResponse::Ok().json(ResponseJson {
            code: StatusCode::OK.as_u16(),
            message: "Logout success".to_string(),
        }),
        Err(e) => map_response_err(e),
    }
}

#[derive(Debug, Serialize)]
struct ValidateResponseJson {
    username: String,
    role: String,
}

#[get("/me")]
async fn handle_validate(
    state: web::Data<UserAppState>,
    req_ext: Option<web::ReqData<Claim>>,
) -> impl Responder {
    let claim = match req_ext {
        Some(req) => req.into_inner(),
        None => {
            return map_response_err(UserError::InvalidCredentials("Invalid claim".to_string()));
        }
    };

    let result = state
        .authentication_service
        .handle_validate(&ValidateQuery { claim })
        .await;

    match result {
        Ok(response) => HttpResponse::Ok().json(ValidateResponseJson {
            username: response.username,
            role: response.role,
        }),
        Err(e) => map_response_err(e),
    }
}

pub struct UserServicePorts<R, B, T, H>
where
    R: Repository,
    B: BlacklistCachedPort,
    T: TokenPort,
    H: HasherPort,
{
    pub repo: R,
    pub blacklist_repo: B,
    pub hasher: H,
    pub tokenizer: T,
}

#[derive(Debug, Default, Getters)]
pub struct UserRoutesConfig {
    pub database_url: String,
    pub database_max_connection: u32,
    pub blacklist_cache_url: String,
    pub jwt_secret: String,
}

#[derive(Debug, Clone)]
pub struct UserRoutes {
    state: web::Data<UserAppState>,
}

impl UserRoutes {
    pub async fn new<R, B, T, H>(ports: UserServicePorts<R, B, T, H>) -> UserResult<Self>
    where
        R: Repository + 'static,
        B: BlacklistCachedPort + 'static,
        T: TokenPort + 'static,
        H: HasherPort + 'static,
    {
        let authentication_service = AuthenticationService::new(
            ports.repo,
            ports.blacklist_repo,
            ports.tokenizer,
            ports.hasher,
        );

        let state = web::Data::new(UserAppState {
            authentication_service,
        });

        Ok(Self { state })
    }

    pub async fn default(config: UserRoutesConfig) -> UserResult<Self> {
        let repo =
            PgRepository::new(config.database_url(), config.database_max_connection()).await?;

        let blacklist_repo =
            RedisBlacklistCachedRepository::new(config.blacklist_cache_url()).await?;

        let tokenizer = JsonWebTokenizer::new(config.jwt_secret().as_bytes());

        let hasher = ArgonHasher::new();

        let authentication_service =
            AuthenticationService::new(repo, blacklist_repo, tokenizer, hasher);

        let state = web::Data::new(UserAppState {
            authentication_service,
        });

        Ok(Self { state })
    }

    pub fn config(&self, cfg: &mut ServiceConfig) {
        let json_config = web::JsonConfig::default()
            .limit(4096)
            .error_handler(|err, _req| {
                let response = map_response_err(map_json_payload_err(&err));
                actix_web::error::InternalError::from_response(err, response).into()
            });

        cfg.app_data(self.state.clone()).service(
            web::scope("/user")
                .app_data(json_config)
                .service(handle_register)
                .service(handle_login)
                .service(handle_logout)
                .service(handle_validate),
        );
    }
}

fn map_json_payload_err(e: &JsonPayloadError) -> UserError {
    UserError::InvalidToken(e.to_string())
}

fn map_response_err(e: UserError) -> HttpResponse {
    let status_code = match e {
        UserError::InvalidCredentials(_) | UserError::MissingToken | UserError::InvalidToken(_) => {
            StatusCode::UNAUTHORIZED
        }
        UserError::AccountLocked => StatusCode::FORBIDDEN,
        UserError::AlreadyExists => StatusCode::CONFLICT,
        UserError::DatabaseError(e) => match e.downcast::<sqlx::error::Error>() {
            Ok(sqlx_err) => match *sqlx_err {
                sqlx::Error::RowNotFound => StatusCode::UNAUTHORIZED,
                _ => StatusCode::INTERNAL_SERVER_ERROR,
            },
            _ => StatusCode::INTERNAL_SERVER_ERROR,
        },
        _ => StatusCode::INTERNAL_SERVER_ERROR,
    };

    let message = match status_code {
        StatusCode::UNAUTHORIZED => "Access denied",
        StatusCode::FORBIDDEN => "Resource Forbidden",
        StatusCode::CONFLICT => "Resource already exists",
        _ => "Internal server error",
    };

    HttpResponse::build(status_code).json(ResponseJson {
        code: status_code.as_u16(),
        message: message.to_string(),
    })
}

#[cfg(test)]
mod test {
    use config::{AppConfig, Config, Env};
    use ports::Authenticator;
    use test_utils::setup_test_containers;

    use crate::{UserRoutes, user::http::UserRoutesConfig};

    #[actix_web::test]
    async fn default_works() {
        setup_test_containers().await.unwrap();

        let Config {
            domain: _,
            port: _,
            database_port: _,
            blacklist_cache_port: _,
            database_url,
            database_max_connection,
            blacklist_cache_url,
            jwt_secret,
        } = AppConfig::new(Env::Development)
            .get_config("./config")
            .unwrap();

        let routes = UserRoutes::default(UserRoutesConfig {
            database_url,
            database_max_connection,
            blacklist_cache_url,
            jwt_secret,
        })
        .await
        .unwrap();

        routes
            .state
            .authentication_service
            .handle_login(&ports::LoginCommand {
                username: "hello".to_string(),
                password: "world".to_string(),
            })
            .await
            .expect("expect ok got error:");
    }
}

#[cfg(test)]
#[dtor::dtor(unsafe)]
fn after_test() {
    use test_utils::cleanup;

    cleanup();
}
