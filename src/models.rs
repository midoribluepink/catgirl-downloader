//! Data models for deserializing image metadata from the API.
//!
//! Optional fields represent metadata that the response may omit or provide as
//! null. These models store the values supplied by the API.

use serde::Deserialize;

/// Metadata identifying a downloadable image file.
#[derive(Debug, Deserialize)]
pub struct ImageFile {
    /// URL from which the image file can be downloaded.
    pub url: String,
    /// File extension provided by the API, used when constructing a filename.
    pub extension: String,
}

/// Optional identifying information about the image's artist.
#[derive(Debug, Deserialize)]
pub struct Artist {
    /// Artist's username, when provided.
    pub username: Option<String>,
    /// Artist's profile reference, when provided.
    pub profile: Option<String>,
}

/// Original and compressed versions of the same image.
#[derive(Debug, Deserialize)]
pub struct Image {
    /// Original file used when saving an image.
    pub original: ImageFile,
    /// Compressed file used for previews.
    pub compressed: ImageFile,
}

/// Optional information about the depicted anime and character.
#[derive(Debug, Deserialize)]
pub struct Anime {
    /// Anime title, when provided.
    pub title: Option<String>,
    /// Character name, when provided.
    pub character: Option<String>,
}

/// Source reference associated with an image.
#[derive(Debug, Deserialize)]
pub struct Source {
    /// Source URL supplied by the API.
    pub url: String,
}

/// Artist and copyright information supplied by the API.
#[derive(Debug, Deserialize)]
pub struct Attribution {
    /// Artist metadata associated with the image.
    pub artist: Artist,
    /// Copyright information associated with the image.
    pub copyright: String,
}

/// Deserialized API response containing image metadata and attribution.
///
/// Deserialization checks the expected field structure and types. The application
/// preserves the API's status flag and does not validate the metadata as a whole.
#[derive(Debug, Deserialize)]
pub struct ApiResponse {
    /// Success flag reported by the API.
    pub success: bool,
    /// Image identifier used with the original extension to construct a filename.
    pub id: String,
    /// Available versions of the image file.
    pub image: Image,
    /// Category assigned to the image by the API.
    pub category: String,
    /// Tags associated with the image.
    pub tags: Vec<String>,
    /// Content rating reported by the API.
    pub rating: String,
    /// Anime and character metadata.
    pub anime: Anime,
    /// Artist and copyright metadata.
    pub attribution: Attribution,
    /// Reference to the source of the image.
    pub source: Source,
}
