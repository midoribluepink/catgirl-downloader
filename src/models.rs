use serde::Deserialize;

// Structures

#[derive(Debug, Deserialize)]
pub struct ImageFile {
    pub url: String,
    pub extension: String,
}

#[derive(Debug, Deserialize)]
pub struct Artist {
    pub username: Option<String>,
    pub profile: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct Image {
    pub original: ImageFile,
    pub compressed: ImageFile,
}

#[derive(Debug, Deserialize)]
pub struct Anime {
    pub title: Option<String>,
    pub character: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct Source {
    pub url: String,
}

#[derive(Debug, Deserialize)]
pub struct Attribution {
    pub artist: Artist,
    pub copyright: String,
}

#[derive(Debug, Deserialize)]
pub struct ApiResponse {
    pub success: bool,
    pub id: String,
    pub image: Image,
    pub category: String,
    pub tags: Vec<String>,
    pub rating: String,
    pub anime: Anime,
    pub attribution: Attribution,
    pub source: Source,
}
