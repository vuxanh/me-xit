#[cfg(test)]
mod test {
    use actix_web::{
        App,
        http::{StatusCode, header::ContentType},
        test,
    };
    use adapters::{UserRoutes, UserServicePorts};
    use middlewares::Auth;
    use ports::MockTokenPort;

    use crate::user::utils::{ResponseJson, init_services};

    //========================
    // Logout tests         //
    //========================
    //
    //
    /// Success flow
    /// With jwt token in the response body
    /// Respond with success
    /// logout success
    #[tokio::test]
    async fn logout_route_works() {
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

        let req = test::TestRequest::post()
            .uri("/user/logout")
            .cookie(auth_cookie)
            .to_request();

        let resp = test::call_service(&app, req).await;
        let status = resp.status();
        let body: ResponseJson =
            serde_json::from_slice(&test::read_body(resp).await.to_vec()).unwrap();

        assert_eq!(body.message, "Logout success");
        assert_eq!(body.code, 200);
        assert_eq!(status, StatusCode::OK);
    }

    /// Fails when request body contains no token
    ///
    /// Error when deserialize json body
    /// Respond with 401 and hide error message
    /// access denied
    #[tokio::test]
    async fn logout_route_fails_no_token_request() {
        let UserServicePorts {
            repo,
            blacklist_repo,
            hasher,
            tokenizer: _,
        } = init_services().await;

        let tokenizer = MockTokenPort::default();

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
            .uri("/user/logout")
            .insert_header(ContentType::json())
            .set_json(serde_json::json!({}))
            .to_request();

        let resp = test::call_service(&app, req).await;
        let status = resp.status();
        let body = &test::read_body(resp).await;

        let body: ResponseJson = serde_json::from_slice(body).unwrap();

        assert_eq!(body.message, "Access denied");
        assert_eq!(body.code, 401);
        assert_eq!(status, StatusCode::UNAUTHORIZED);
    }

    /// Fails with blacklist repo cache errors
    ///
    /// Respond with 500 and hide error message
    /// Internal server error
    #[tokio::test]
    async fn logout_route_fails_with_blacklist_repo_error() {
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
            .uri("/user/logout")
            .insert_header(ContentType::json())
            .set_json(serde_json::json!(
                {
                    "token": "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJ1c2VybmFtZSI6ImhlbGxvIiwianRpIjoianRpIiwiZXhwIjoxMDAsInJvbGUiOiJndWVzdCJ9.-S2-IHvz-8QuihMA4aP3cfqOTqeuKA76au9-7SlEIIo"
                }
            ))
            .to_request();

        let resp = test::call_service(&app, req).await;
        let status = resp.status();
        let body: ResponseJson =
            serde_json::from_slice(&test::read_body(resp).await.to_vec()).unwrap();

        assert_eq!(body.message, "Access denied");
        assert_eq!(body.code, 401);
        assert_eq!(status, StatusCode::UNAUTHORIZED);
    }

    /// Fails with tokenizer errors
    ///
    /// Respond with 500 and hide error message
    /// Internal server error
    #[tokio::test]
    async fn logout_route_fails_with_middleware_token_error() {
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
            .uri("/user/logout")
            .insert_header(ContentType::json())
            .set_json(serde_json::json!(
                {
                    "token": "mock_token"
                }
            ))
            .to_request();

        let resp = test::call_service(&app, req).await;
        let status = resp.status();
        let body: ResponseJson =
            serde_json::from_slice(&test::read_body(resp).await.to_vec()).unwrap();

        assert_eq!(body.message, "Access denied");
        assert_eq!(body.code, 401);
        assert_eq!(status, StatusCode::UNAUTHORIZED);
    }
}
