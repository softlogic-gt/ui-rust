mod common;

use laravel::testing::prelude::*;

/// Every route `Auth::routes(['verify' => true])` registers exists, at the same URL and method.
#[laravel::test(app = common::create)]
async fn the_routes_php_registers_exist(app: Application) {
    let routes = common::fixture("routes");

    for route in routes.as_array().expect("routes") {
        let uri = route["uri"]
            .as_str()
            .expect("a uri")
            .replace("{token}", "x")
            .replace("{id}", "1")
            .replace("{hash}", "x");
        for method in route["methods"].as_array().expect("methods") {
            let status = match method.as_str().expect("a method") {
                "GET" => app.get(&uri).await.status(),
                _ => app.post(&uri).await.status(),
            };

            assert!(status != 404 && status != 405, "{method} {uri} answered {status}");
        }
    }
}

#[laravel::test(app = common::create)]
async fn a_route_php_does_not_have_is_not_there(app: Application) {
    app.get("/register/extra").await.assert_not_found();
}
