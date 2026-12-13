//! Checks the hand-written client setup and a few of render-openapi's patches against a local
//! stub server. No network access to Render.

use render_api::Client;
use serde_json::json;
use wiremock::matchers::{header, method, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};

#[tokio::test]
async fn sends_the_api_key_and_decodes_a_list() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/services"))
        .and(query_param("limit", "1"))
        .and(header("authorization", "Bearer rnd_test"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([])))
        .expect(1)
        .mount(&server)
        .await;

    let client = Client::with_api_key_and_base_url("rnd_test", &server.uri()).unwrap();
    let services = client.list_services().limit(1).send().await.unwrap();
    assert!(services.is_empty());
}

#[tokio::test]
async fn null_workflow_list_decodes() {
    // render-openapi marks GET /workflows nullable: the API returns `null` for an empty workspace.
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/workflows"))
        .respond_with(ResponseTemplate::new(200).set_body_raw("null", "application/json"))
        .mount(&server)
        .await;

    let client = Client::with_api_key_and_base_url("rnd_test", &server.uri()).unwrap();
    let workflows = client.list_workflows().send().await.unwrap();
    assert!(workflows.into_inner().is_none());
}

#[tokio::test]
async fn declared_errors_are_typed() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/services/srv-missing"))
        .respond_with(ResponseTemplate::new(404).set_body_json(json!({"id": "not-found", "message": "not found"})))
        .mount(&server)
        .await;

    let client = Client::with_api_key_and_base_url("rnd_test", &server.uri()).unwrap();
    let err = client.retrieve_service().service_id("srv-missing").send().await.unwrap_err();
    match err {
        render_api::Error::ErrorResponse(r) => {
            assert_eq!(r.status().as_u16(), 404);
            assert_eq!(r.message.as_deref(), Some("not found"));
        }
        other => panic!("expected a typed error response, got {other:?}"),
    }
}

#[test]
fn rejects_an_api_key_that_cannot_be_a_header() {
    assert!(Client::with_api_key("bad\nkey").is_err());
}
