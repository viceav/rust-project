use std::collections::HashMap;

use serde::Deserialize;

#[derive(Deserialize)]
pub struct QueryResponse {
    pub query: Query,
}

#[derive(Deserialize)]
pub struct Query {
    pub pages: HashMap<String, Pages>,
}

#[derive(Deserialize)]
pub struct Pages {
    pub imageinfo: Vec<ImageInfo>,
}

#[derive(Deserialize)]
pub struct ImageInfo {
    pub url: String,
}
