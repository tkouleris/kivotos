use std::path::PathBuf;

/// `~/.local/share/kivotos/`
pub fn data_dir() -> PathBuf {
    dirs::data_dir()
        .unwrap_or_else(|| home_dir().join(".local/share"))
        .join("kivotos")
}

/// `~/.local/share/kivotos/kivotos.db`
pub fn db_path() -> PathBuf {
    data_dir().join("kivotos.db")
}

pub fn home_dir() -> PathBuf {
    dirs::home_dir().unwrap_or_else(|| PathBuf::from("/"))
}

/// `~/.local/share/kivotos/media/`
pub fn media_dir() -> PathBuf {
    data_dir().join("media")
}
