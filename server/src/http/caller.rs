use std::net::SocketAddr;

use axum::extract::{ConnectInfo, FromRequestParts};
use axum::http::header::USER_AGENT;
use axum::http::request::Parts;

use super::errors::ApiError;
use crate::accounts::device_names::device_name;
use crate::accounts::model::ComingFrom;
use crate::coordinate::Coordinate;
use crate::households::model::Hosting;
use crate::members::model::TunnelStatus;

const CLOUD_ADDRESS_HEADERS: [&str; 1] = ["x-real-ip"];
const TUNNEL_ADDRESS_HEADERS: [&str; 2] = ["cf-connecting-ip", "x-forwarded-for"];
const UNKNOWN_NETWORK: &str = "unknown";

pub struct Caller {
    pub network: String,
    pub is_on_this_computer: bool,
    pub device: String,
}

impl Caller {
    pub fn coming_from(&self) -> ComingFrom<'_> {
        ComingFrom {
            network: &self.network,
            device: &self.device,
        }
    }
}

fn device_of(parts: &Parts) -> String {
    device_name(
        parts
            .headers
            .get(USER_AGENT)
            .and_then(|value| value.to_str().ok()),
    )
}

fn first_address(parts: &Parts, headers: &[&str]) -> Option<String> {
    headers.iter().find_map(|name| {
        parts
            .headers
            .get(*name)
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.split(',').next())
            .map(|address| address.trim().to_string())
            .filter(|address| !address.is_empty())
    })
}

impl FromRequestParts<Coordinate> for Caller {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        coordinate: &Coordinate,
    ) -> Result<Caller, ApiError> {
        if coordinate.hosting() == Hosting::Cloud {
            return Ok(Caller {
                network: first_address(parts, &CLOUD_ADDRESS_HEADERS)
                    .unwrap_or_else(|| UNKNOWN_NETWORK.into()),
                is_on_this_computer: false,
                device: device_of(parts),
            });
        }
        let forwarded_for = first_address(parts, &TUNNEL_ADDRESS_HEADERS);
        let socket = parts
            .extensions
            .get::<ConnectInfo<SocketAddr>>()
            .map(|info| info.0);
        let socket_network = socket.map(|socket| socket.ip().to_string());
        let network = match coordinate.tunnel() {
            TunnelStatus::Opening | TunnelStatus::Ready { .. } => forwarded_for.clone(),
            TunnelStatus::Off | TunnelStatus::Stopped => None,
        }
        .or(socket_network)
        .unwrap_or_else(|| UNKNOWN_NETWORK.into());
        Ok(Caller {
            network,
            is_on_this_computer: forwarded_for.is_none()
                && socket.is_some_and(|socket| socket.ip().is_loopback()),
            device: device_of(parts),
        })
    }
}
