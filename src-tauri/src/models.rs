use serde::Serialize;

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Group {
    pub id: i64,
    pub name: String,
    pub command_template: String,
    pub image_path: Option<String>,
    pub sort_order: i64,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Game {
    pub id: i64,
    pub group_id: i64,
    pub name: String,
    pub rom_path: String,
    pub boxart_path: Option<String>,
    pub cart_image_path: Option<String>,
    pub manual_pdf_path: Option<String>,
    pub last_played: Option<String>,
    pub play_count: i64,
    pub created_at: String,
}
