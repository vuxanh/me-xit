#[cfg(test)]
mod test {
    use actix_web::{
        App,
        cookie::{Cookie, time::Duration},
        http::{StatusCode, header::ContentType},
        test,
    };
    use adapters::{UserRoutes, UserServicePorts};
    use middlewares::Auth;

    use crate::user::utils::{ResponseJson, ResponseJsonValidate, init_services};

    //========================
    // Validate tests       //
    //========================
    //
    //
    /// Success flow
    /// Request with jwt in session cookie
    /// Responds with username and role
    /// Validate success
    #[tokio::test]
    async fn validate_works() {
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

        let req = test::TestRequest::get()
            .uri("/user/me")
            .cookie(auth_cookie)
            .to_request();

        let resp = test::call_service(&app, req).await;

        let status = resp.status();
        assert_eq!(status, StatusCode::OK);

        let body: ResponseJsonValidate =
            serde_json::from_slice(&test::read_body(resp).await.to_vec()).unwrap();

        assert_eq!(body.username, "hello");
        assert_eq!(body.role, "User");
    }

    #[tokio::test]
    async fn validate_fails_invalid_token() {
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

        let auth_cookie = Cookie::build("__Host-auth", "invalid")
            .http_only(true)
            .path("/")
            .secure(true)
            .max_age(Duration::hours(1))
            .finish();

        let req = test::TestRequest::get()
            .uri("/user/me")
            .cookie(auth_cookie)
            .to_request();

        let resp = test::call_service(&app, req).await;

        let status = resp.status();
        assert_eq!(status, StatusCode::UNAUTHORIZED);

        let body: ResponseJson =
            serde_json::from_slice(&test::read_body(resp).await.to_vec()).unwrap();

        assert_eq!(body.message, "Access denied");
        assert_eq!(body.code, 401);
    }

    #[tokio::test]
    async fn validate_fails_no_token() {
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

        let req = test::TestRequest::get().uri("/user/me").to_request();

        let resp = test::call_service(&app, req).await;

        let status = resp.status();
        assert_eq!(status, StatusCode::UNAUTHORIZED);

        let body: ResponseJson =
            serde_json::from_slice(&test::read_body(resp).await.to_vec()).unwrap();

        assert_eq!(body.message, "Access denied");
        assert_eq!(body.code, 401);
    }
}
