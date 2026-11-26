#![allow(unused)]

use std::io::{BufRead, Write};
use chrono::{DateTime, Utc};
use serde_json::Value as JsonValue;

#[derive(serde::Deserialize)]
struct Record {
    roomid: u32,
    time: u64,
    #[serde(flatten)]
    inner: JsonPackage,
}

#[derive(Debug, serde::Deserialize)]
#[serde(tag = "type", content = "payload")]
enum JsonPackage {
    InitRequest(JsonValue),
    InitResponse(JsonValue),
    HeartbeatRequest,
    HeartbeatResponse(u32),
    Json(JsonValue),
    Multi(Vec<JsonPackage>),
}

#[derive(Debug, serde::Serialize)]
struct LogEntry {
    ts: chrono::DateTime<Utc>,
    msg: String,
    is_delete: bool,
    uid: u128,
    uname: String,
}

#[inline]
pub fn to<D: serde::de::DeserializeOwned>(value: &JsonValue) -> Result<D, serde_json::Error>
{
    D::deserialize(value)
}

fn main() {
    let mut args = std::env::args_os();
    let _ = args.next();
    let input = std::io::BufReader::new(std::fs::File::open(args.next().unwrap()).unwrap());
    let mut output = std::fs::OpenOptions::new().create_new(true).append(true).open(args.next().unwrap()).unwrap();

    let mut process_single_value = |json: JsonValue| {
        let obj = json.as_object().unwrap();
        let cmd = obj.get("cmd").unwrap().as_str().unwrap();
        if cmd == "DANMU_MSG" {
            let raw = &obj["info"];
            let info = &raw[0];
            let user = &raw[2];
            let ts: i64 = to(&info[4]).unwrap();
            let msg = to(&raw[1]).unwrap();
            let uid = to(&user[0]).unwrap();
            let uname = to(&user[1]).unwrap();
            let ts = DateTime::from_timestamp_millis(ts).unwrap();
            let res = LogEntry { ts, msg, is_delete: false, uid, uname };
            serde_json::to_writer(&output, &res).unwrap();
            output.write_all(b"\n").unwrap();
        }
    };

    for line in input.lines() {
        let line = line.unwrap();
        let record: Record = serde_json::from_str(&line).unwrap();
        match record.inner {
            JsonPackage::Json(json) => {
                process_single_value(json)
            },
            JsonPackage::Multi(json_packages) => {
                for package in json_packages {
                    match package {
                        JsonPackage::Json(json) => {
                            process_single_value(json)
                        }
                        _ => panic!()
                    }
                }
            },
            _ => continue,
        }
    }
}
