use rusqlite::types::{Assign, FromSql, FromSqlError, FromSqlResult, ToSql, ValueRef};
use serde::{Deserialize, Serialize};

/// Shape of the boxart in a group: tall boxes or wide boxes.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Orientation {
    #[default]
    Portrait,
    Landscape,
}

impl Orientation {
    fn as_str(self) -> &'static str {
        match self {
            Orientation::Portrait => "portrait",
            Orientation::Landscape => "landscape",
        }
    }
}

impl ToSql for Orientation {
    fn to_sql(&self, a: Assign) -> rusqlite::Result<()> {
        self.as_str().to_sql(a)
    }
}

impl FromSql for Orientation {
    fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
        match value.as_str()? {
            "portrait" => Ok(Orientation::Portrait),
            "landscape" => Ok(Orientation::Landscape),
            _ => Err(FromSqlError::InvalidType),
        }
    }
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Group {
    pub id: i64,
    pub name: String,
    pub command_template: String,
    pub image_path: Option<String>,
    pub boxart_orientation: Orientation,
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
