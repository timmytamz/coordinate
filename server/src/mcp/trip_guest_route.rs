use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use axum::{Json, Router};
use serde_json::{Value, json};

use super::protocol::{
    INVALID_PARAMS, METHOD_NOT_FOUND, PARSE_ERROR, RpcRequest, failure, success, tool_reply,
};
use super::session::initialize_result_with;
use super::tool_calls::ToolOutcome;
use super::trip_catalogue::{GUEST_INSTRUCTIONS, shared_trip_tools};
use super::trip_tool_calls::call_on_trip;
use crate::coordinate::Coordinate;
use crate::http::errors::ApiError;
use crate::trips::access::TripAccess;

pub fn routes() -> Router<Coordinate> {
    Router::new().route("/mcp/trip/{key}", post(handle))
}

async fn handle(
    State(coordinate): State<Coordinate>,
    Path(key): Path<String>,
    body: String,
) -> Result<Response, ApiError> {
    let access = coordinate.trip_access_as_guest(&key).await?;
    let Ok(request) = serde_json::from_str::<RpcRequest>(&body) else {
        return Ok(Json(failure(
            Value::Null,
            PARSE_ERROR,
            "That wasn't a JSON-RPC request",
        ))
        .into_response());
    };
    let Some(id) = request.id.clone() else {
        return Ok(StatusCode::ACCEPTED.into_response());
    };
    let reply = match request.method.as_str() {
        "initialize" => success(
            id,
            initialize_result_with(&request.params, GUEST_INSTRUCTIONS),
        ),
        "ping" => success(id, json!({})),
        "tools/list" => success(id, json!({ "tools": shared_trip_tools(true) })),
        "tools/call" => call(&coordinate, &access, id, &request.params).await,
        _ => failure(id, METHOD_NOT_FOUND, "Coordinate doesn't offer that method"),
    };
    Ok(Json(reply).into_response())
}

async fn call(coordinate: &Coordinate, access: &TripAccess, id: Value, params: &Value) -> Value {
    let tool_name = params["name"].as_str().unwrap_or_default();
    let arguments = params.get("arguments").cloned().unwrap_or(Value::Null);
    match call_on_trip(coordinate, access, tool_name, arguments).await {
        Ok(ToolOutcome::Answer(text)) => success(id, tool_reply(text, false)),
        Ok(ToolOutcome::UnknownTool) => failure(
            id,
            INVALID_PARAMS,
            &format!("There is no tool called {tool_name}"),
        ),
        Err(problem) => success(id, tool_reply(problem.to_string(), true)),
    }
}
