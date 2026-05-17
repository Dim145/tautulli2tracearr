use serde_json::{Value, json};

use crate::tracearr::types::Health;

/// Tautulli `get_server_identity` returns an array with one object.
pub fn map_server_identity(health: &Health, server_id_filter: Option<&str>) -> Value {
    let server = pick_server(health, server_id_filter);
    let machine_id = server.map(|s| s.id.clone()).unwrap_or_default();
    let version = health.version.clone().unwrap_or_default();

    json!([{
        "machine_identifier": machine_id,
        "version": version,
    }])
}

/// Tautulli `get_server_info` returns a single object describing the PMS.
pub fn map_server_info(health: &Health, server_id_filter: Option<&str>) -> Value {
    let server = pick_server(health, server_id_filter);
    json!({
        "pms_identifier": server.map(|s| s.id.clone()).unwrap_or_default(),
        "pms_name": server.and_then(|s| s.name.clone()).unwrap_or_else(|| "Tracearr".to_string()),
        "pms_version": health.version.clone().unwrap_or_default(),
        "pms_platform": server.and_then(|s| s.kind.clone()).unwrap_or_default(),
        "pms_ip": "",
        "pms_port": "",
        "pms_ssl": "0",
        "pms_url": "",
        "pms_plexpass": "0",
        "pms_is_remote": "0",
        "pms_is_cloud": "0",
        "pms_url_manual": "0",
    })
}

/// Tautulli `status` ping. Some clients accept either envelope shape.
pub fn map_status(health: &Health) -> Value {
    json!({
        "result": health.status,
        "message": "Ok",
    })
}

fn pick_server<'a>(
    health: &'a Health,
    server_id_filter: Option<&str>,
) -> Option<&'a crate::tracearr::types::HealthServer> {
    match server_id_filter {
        Some(id) => health.servers.iter().find(|s| s.id == id),
        None => health.servers.first(),
    }
}
