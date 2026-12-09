pub mod installed;

use std::future::Future;
use std::pin::Pin;

use axum::Router;
use axum::http::Method;
use serde_json::Value;

use crate::coordinate::Coordinate;
use crate::help::model::HelpSection;
use crate::mcp::agent_context::AgentContext;
use crate::mcp::tool_calls::ToolOutcome;
use crate::members::model::Actor;
use crate::platform::errors::HouseholdResult;
use crate::releases::release::ProductReleases;

pub type AddOnFuture<'call, T> = Pin<Box<dyn Future<Output = HouseholdResult<T>> + Send + 'call>>;

#[derive(Clone, Copy)]
pub enum Change<'call> {
    Request {
        method: &'call Method,
        route: &'call str,
    },
    Tool(&'call str),
}

fn nothing_to_do<'call>() -> AddOnFuture<'call, ()> {
    Box::pin(async { Ok(()) })
}

/// why: lets another build extend Coordinate without changing this code; with no add-ons nothing here does anything.
pub trait AddOn: Send + Sync {
    fn routes(&self) -> Router<Coordinate> {
        Router::new()
    }

    fn tools(&self) -> Vec<Value> {
        Vec::new()
    }

    fn releases(&self) -> Option<ProductReleases> {
        None
    }

    fn help_sections(&self) -> Vec<HelpSection> {
        Vec::new()
    }

    fn call_tool<'call>(
        &'call self,
        _context: &'call AgentContext,
        _tool_name: &'call str,
        _arguments: &'call Value,
    ) -> AddOnFuture<'call, ToolOutcome> {
        Box::pin(async { Ok(ToolOutcome::UnknownTool) })
    }

    fn allow_change<'call>(
        &'call self,
        _coordinate: &'call Coordinate,
        _household_id: &'call str,
        _actor: &'call Actor,
        _change: Change<'call>,
    ) -> AddOnFuture<'call, ()> {
        nothing_to_do()
    }

    fn household_started<'call>(
        &'call self,
        _coordinate: &'call Coordinate,
        _household_id: &'call str,
    ) -> AddOnFuture<'call, ()> {
        nothing_to_do()
    }

    fn household_closing<'call>(
        &'call self,
        _coordinate: &'call Coordinate,
        _household_id: &'call str,
    ) -> AddOnFuture<'call, ()> {
        nothing_to_do()
    }

    fn account_deleting<'call>(
        &'call self,
        _coordinate: &'call Coordinate,
        _account_id: &'call str,
    ) -> AddOnFuture<'call, ()> {
        nothing_to_do()
    }

    fn household_deleted<'call>(
        &'call self,
        _coordinate: &'call Coordinate,
        _household_id: &'call str,
    ) -> AddOnFuture<'call, ()> {
        nothing_to_do()
    }
}
