use std::io::Result as IoResult;
use std::{collections::BTreeSet, io::Write, net::TcpStream};

use serde_json::{Value, json};
use zipeek_image_server::protocol::GenerateRequest;

use super::ai_fixture::{headers, respond};

const PREFIX: &str = "/image-fixture";
const FIXTURE_SVG: &str = "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"512\" height=\"512\" viewBox=\"0 0 512 512\"><rect width=\"512\" height=\"512\" fill=\"#e0f2fe\"/><circle cx=\"160\" cy=\"256\" r=\"80\" fill=\"#7c3aed\"/><rect x=\"280\" y=\"176\" width=\"120\" height=\"160\" fill=\"#16a34a\"/></svg>";

#[derive(Default)]
pub(super) struct ImageFixture {
    jobs: BTreeSet<String>,
}

impl ImageFixture {
    pub(super) fn handle(
        &mut self,
        stream: &mut TcpStream,
        method: &str,
        path: &str,
        body: &Value,
    ) -> Option<IoResult<()>> {
        let path = path.strip_prefix(PREFIX)?;
        Some(self.respond(stream, method, path, body))
    }

    fn respond(
        &mut self,
        stream: &mut TcpStream,
        method: &str,
        path: &str,
        body: &Value,
    ) -> IoResult<()> {
        match (method, path) {
            ("OPTIONS", _) => respond(stream, 204, json!({})),
            ("GET", "/health") => respond(stream, 200, json!({"status":"ok", "backend":"sdxl"})),
            ("POST", "/v1/images") => {
                if !serde_json::from_value::<GenerateRequest>(body.clone())
                    .is_ok_and(|request| request.validate())
                {
                    return respond(stream, 400, json!({"code":"invalid_request"}));
                }
                let id = format!("00000000-0000-4000-8000-{:012x}", self.jobs.len() + 1);
                self.jobs.insert(id.clone());
                respond(stream, 202, json!({"id":id,"status":"queued"}))
            }
            ("GET", path) if path.starts_with("/v1/jobs/") => {
                let id = &path["/v1/jobs/".len()..];
                if !self.jobs.contains(id) {
                    return respond(stream, 404, json!({"code":"job_not_found"}));
                }
                respond(
                    stream,
                    200,
                    json!({"id":id,"status":"completed","image_url":format!("/v1/images/{id}")}),
                )
            }
            ("GET", path) if path.starts_with("/v1/images/") => {
                if !self.jobs.contains(&path["/v1/images/".len()..]) {
                    return respond(stream, 404, json!({"code":"image_not_found"}));
                }
                headers(stream, 200, "image/svg+xml", Some(FIXTURE_SVG.len()))?;
                stream.write_all(FIXTURE_SVG.as_bytes())
            }
            _ => respond(stream, 404, json!({"error":"Unknown image fixture path"})),
        }
    }
}
