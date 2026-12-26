#![allow(dead_code)]
use serde_json::{ self, Value };

#[derive(Debug)]
pub struct Stats {
    pub total: u32,
    pub running: u32,
    pub with_gps: u32,
    pub delayed: u32
}

#[derive(Debug, Clone)]
pub struct Train {
    pub id: String,
    pub to: String,
    pub from: String,
    pub lat: Option<f32>,
    pub lng: Option<f32>,
    pub train_code    : String,
    pub name          : String,
    pub status        : String,
    pub direction     : String,
    pub delay         : u32,
    pub next_station  : Option<String>,
    pub country       : String,
    pub platform      : Option<String>,
    pub scheduled_dep : Option<String>,
    pub last_updated  : Option<String>
}

#[derive(Debug)]
pub struct Data {
    pub trains: Vec<Train>,
    pub stats: Stats,
    pub fetched_at: String
}

pub fn parse_data(data: String) -> Data {
    let json_data:Value = serde_json::from_str(&data).unwrap();
    let mut trains = vec!();
    for train in json_data["trains"].as_array().unwrap() {
        let train = Train {
            id  : to_string(&train["id"]).unwrap(),
            to: to_string(&train["to"]).unwrap(),
            from: to_string(&train["from"]).unwrap(),
            lat : to_f32(&train["lat"]),
            lng : to_f32(&train["lng"]),
            train_code: to_string(&train["trainCode"]).unwrap(),
            name: to_string(&train["name"]).unwrap(),
            status: to_string(&train["status"]).unwrap(),
            direction: to_string(&train["direction"]).unwrap(),
            delay: to_u32(&train["delay"]).unwrap(),
            next_station: to_string(&train["nextStation"]),
            country: to_string(&train["country"]).unwrap(),
            platform: to_string(&train["platform"]),
            scheduled_dep: to_string(&train["scheduledDep"]),
            last_updated: to_string(&train["lastUpdated"])
        };
        trains.push(train);
    }

    let stats = &json_data["stats"];
    let stats = Stats {
        total: to_u32(&stats["total"]).unwrap(),
        running: to_u32(&stats["running"]).unwrap(),
        with_gps: to_u32(&stats["withGPS"]).unwrap(),
        delayed: to_u32(&stats["delayed"]).unwrap()
    };

    Data {
        trains: trains,
        stats: stats,
        fetched_at: to_string(&json_data["fetchedAt"]).unwrap()
    }
}

fn to_u32(val: &Value) -> Option<u32> {
    if let Value::Number(n) = val {
        Some(n.as_u64().unwrap() as u32)
    } else { None }
}

fn to_f32(val: &Value) -> Option<f32> {
    if let Value::Number(n) = val {
        Some(n.as_f64().unwrap() as f32)
    } else { None }
}

fn to_string(val: &Value) -> Option<String> {
    if let Value::String(s) = val { Some(s.to_owned()) } else { None }
}

