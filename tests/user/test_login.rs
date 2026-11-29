#[cfg(test)]
mod test {
    use actix_web::{
        App,
        http::{StatusCode, header::ContentType},
        test,
    };
    use adapters::{UserRoutes, UserServicePorts};
    use error::UserError;
    use middlewares::Auth;
    use ports::MockRepository;

    use crate::user::utils::{ResponseJson, init_services};

    //========================
    //  Login tests         //
    //========================
    //
    //
    /// Success flow
    /// with username and password
    /// responds with http_only cookie
    /// status code OK
    /// login success
    #[tokio::test]
    async fn login_route_works() {
        let UserServicePorts {
            repo,
            blacklist_repo,
            hasher,
            tokenizer,
        } = init_services().await;

        let routes = UserRoutes::new(UserServicePorts {
            repo,
            blacklist_repo,
            hasher,
            tokenizer,
        })
        .await
        .unwrap();
        let auth = Auth::new();

        let app =
            test::init_service(App::new().configure(|cfg| routes.config(cfg)).wrap(auth)).await;

        let req = test::TestRequest::post()
            .uri("/user/login")
            .insert_header(ContentType::json())
            .set_json(serde_json::json!(
                {
                    "username": "hello",
                    "password": "world"
                }
            ))
            .to_request();

        let resp = test::call_service(&app, req).await;

        let auth_cookie = resp
            .response()
            .cookies()
            .find(|c| c.name() == "__Host-auth")
            .unwrap();

        println!("auth: {}", auth_cookie);
        assert!(!auth_cookie.value().is_empty());

        let status = resp.status();
        let body: ResponseJson =
            serde_json::from_slice(&test::read_body(resp).await.to_vec()).unwrap();

        assert_eq!(status, StatusCode::OK);
        assert_eq!(body.code, 200);
        assert_eq!(body.message, "Login success");
    }

    /// Fails with invalid password
    ///
    /// should respond with 401
    /// access denied
    #[tokio::test]
    async fn login_route_fails_invalid_password() {
        let UserServicePorts {
            repo,
            blacklist_repo,
            hasher,
            tokenizer,
        } = init_services().await;

        let routes = UserRoutes::new(UserServicePorts {
            repo,
            blacklist_repo,
            hasher,
            tokenizer,
        })
        .await
        .unwrap();
        let auth = Auth::new();

        let app =
            test::init_service(App::new().configure(|cfg| routes.config(cfg)).wrap(auth)).await;

        let req = test::TestRequest::post()
            .uri("/user/login")
            .insert_header(ContentType::json())
            .set_json(serde_json::json!(
                {
                    "username": "hello",
                    "password": "password"
                }
            ))
            .to_request();

        let resp = test::call_service(&app, req).await;

        let status = resp.status();
        let body: ResponseJson =
            serde_json::from_slice(&test::read_body(resp).await.to_vec()).unwrap();

        assert_eq!(status, StatusCode::UNAUTHORIZED);
        assert_eq!(body.code, 401);
        assert_eq!(body.message, "Access denied");
    }

    /// Fails with invalid username
    ///
    /// should respond with 401
    /// access denied
    #[tokio::test]
    async fn login_route_fails_invalid_username() {
        let UserServicePorts {
            repo,
            blacklist_repo,
            hasher,
            tokenizer,
        } = init_services().await;

        let routes = UserRoutes::new(UserServicePorts {
            repo,
            blacklist_repo,
            hasher,
            tokenizer,
        })
        .await
        .unwrap();
        let auth = Auth::new();
        let app =
            test::init_service(App::new().configure(|cfg| routes.config(cfg)).wrap(auth)).await;

        let req = test::TestRequest::post()
            .uri("/user/login")
            .insert_header(ContentType::json())
            .set_json(serde_json::json!(
                {
                    "username": "username",
                    "password": "world"
                }
            ))
            .to_request();

        let resp = test::call_service(&app, req).await;

        let status = resp.status();
        let body: ResponseJson =
            serde_json::from_slice(&test::read_body(resp).await.to_vec()).unwrap();

        assert_eq!(status, StatusCode::UNAUTHORIZED);
        assert_eq!(body.code, 401);
        assert_eq!(body.message, "Access denied");
    }

    /// Fails with repository error
    ///
    /// Read/write/access error from the repository
    /// Should log error out with message
    /// Respond with 401 and hide error message
    /// access denied
    #[tokio::test]
    async fn login_route_fails_with_repo_error() {
        let UserServicePorts {
            repo: _,
            blacklist_repo,
            hasher,
            tokenizer,
        } = init_services().await;

        let mut repo = MockRepository::default();

        repo.expect_get_user_password_by_username()
            .once()
            .returning(|_| {
                Err(UserError::DatabaseError(Box::new(
                    sqlx::error::Error::RowNotFound,
                )))
            });

        let routes = UserRoutes::new(UserServicePorts {
            repo,
            blacklist_repo,
            tokenizer,
            hasher,
        })
        .await
        .unwrap();

        let auth = Auth::new();

        let app =
            test::init_service(App::new().configure(|cfg| routes.config(cfg)).wrap(auth)).await;

        let req = test::TestRequest::post()
            .uri("/user/login")
            .insert_header(ContentType::json())
            .set_json(serde_json::json!(
                {
                    "username": "hello",
                    "password": "world"
                }
            ))
            .to_request();

        let resp = test::call_service(&app, req).await;

        let status = resp.status();
        let body: ResponseJson =
            serde_json::from_slice(&test::read_body(resp).await.to_vec()).unwrap();

        assert_eq!(status, StatusCode::UNAUTHORIZED);
        assert_eq!(body.code, 401);
        assert_eq!(body.message, "Access denied");
    }

    /// Fails with hasher error
    ///
    /// Error in the hasher.
    /// Decode/verify password errors
    /// Respond with 401 and hide error message
    /// access denied
    #[tokio::test]
    async fn login_route_fails_with_hasher_error() {
        let UserServicePorts {
            repo,
            blacklist_repo,
            hasher,
            tokenizer,
        } = init_services().await;

        let routes = UserRoutes::new(UserServicePorts {
            repo,
            blacklist_repo,
            tokenizer,
            hasher,
        })
        .await
        .unwrap();

        let auth = Auth::new();

        let app =
            test::init_service(App::new().configure(|cfg| routes.config(cfg)).wrap(auth)).await;

        let req = test::TestRequest::post()
            .uri("/user/login")
            .insert_header(ContentType::json())
            .set_json(serde_json::json!(
                {
                    "username": "hello_invalid_hash",
                    "password": "world"
                }
            ))
            .to_request();

        let resp = test::call_service(&app, req).await;

        let status = resp.status();
        let body: ResponseJson =
            serde_json::from_slice(&test::read_body(resp).await.to_vec()).unwrap();

        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
        assert_eq!(body.code, 500);
        assert_eq!(body.message, "Internal server error");
    }
}
