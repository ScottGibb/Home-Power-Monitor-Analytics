use axum::Json;

use super::types::VersionResponse;
use crate::metadata;

pub(super) async fn version() -> Json<VersionResponse> {
    Json(VersionResponse {
        schema_version: metadata::schema(),
        compile_time: metadata::compile_time(),
        commit_hash: metadata::short_hash(),
        is_dirty_build: metadata::is_dirty(),
        tag_description: metadata::tag_describe(),
        last_author: metadata::last_author(),
    })
}
