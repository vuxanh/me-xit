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
    use ports::MockHasherPort;

    use crate::user::utils::{ResponseJson, init_services};

    //========================
    // Register tests       //
    //========================
    //
    //
    /// Success flow
    /// Request with username and password
    /// Responds with success
    /// register success
    #[tokio::test]
    async fn register_works() {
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
            .uri("/user/register")
            .insert_header(ContentType::json())
            .set_json(serde_json::json!(
                {
                    "username": "register_works_hello",
                    "password": "register_works_world"
                }
            ))
            .to_request();

        let resp = test::call_service(&app, req).await;

        let status = resp.status();
        let body: ResponseJson =
            serde_json::from_slice(&test::read_body(resp).await.to_vec()).unwrap();

        assert_eq!(status, StatusCode::OK);
        assert_eq!(body.code, 200);
        assert_eq!(body.message, "Login success");
    }

    /// Register fails with duplicated username
    /// Responds with conflict
    /// Resource already exists
    #[tokio::test]
    async fn register_fails_duplicate_username() {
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
            .uri("/user/register")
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

        assert_eq!(status, StatusCode::CONFLICT);
        assert_eq!(body.code, 409);
        assert_eq!(body.message, "Resource already exists");
    }

    /// Register fails with hasher error
    /// Responds with 500
    /// Internal server error
    #[tokio::test]
    async fn register_fails_with_hasher_fail() {
        let UserServicePorts {
            repo,
            blacklist_repo,
            hasher: _,
            tokenizer,
        } = init_services().await;

        let mut hasher = MockHasherPort::default();
        hasher
            .expect_hash()
            .once()
            .returning(|_| Err(UserError::CodecError("error".to_string())));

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
            .uri("/user/register")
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

        assert_eq!(body.message, "Internal server error");
        assert_eq!(body.code, 500);
        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    }
}
