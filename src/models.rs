use serde::Deserialize;

// Structures

#[derive(Debug, Deserialize)]
pub(crate) struct ImageFile {
    pub(crate) url: String,
    pub(crate) extension: String,
}

#[derive(Debug, Deserialize)]
pub(crate) struct Artist {
    pub(crate) username: Option<String>,
    pub(crate) profile: Option<String>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct Image {
    pub(crate) original: ImageFile,
    pub(crate) compressed: ImageFile,
}

#[derive(Debug, Deserialize)]
pub(crate) struct Anime {
    pub(crate) title: Option<String>,
    pub(crate) character: Option<String>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct Source {
    pub(crate) url: String,
}

#[derive(Debug, Deserialize)]
pub(crate) struct Attribution {
    pub(crate) artist: Artist,
    pub(crate) copyright: String,
}

#[derive(Debug, Deserialize)]
pub(crate) struct ApiResponse {
    pub(crate) success: bool,
    pub(crate) id: String,
    pub(crate) image: Image,
    pub(crate) category: String,
    pub(crate) tags: Vec<String>,
    pub(crate) rating: String,
    pub(crate) anime: Anime,
    pub(crate) attribution: Attribution,
    pub(crate) source: Source,
}
