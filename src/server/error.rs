use std::path::PathBuf;
use thiserror::Error;

use crate::app;

#[derive(Error, Debug)]
pub enum APIError {
	#[error("API version header is missing")]
	MissingAPIVersionHeader,
	#[error("Could not read API version header")]
	InvalidAPIVersionHeader,
	#[error("Could not parse API version header")]
	APIVersionHeaderParse,
	#[error("Unsupported API version")]
	UnsupportedAPIVersion,
	#[error("Could not encode authorization token")]
	AuthorizationTokenEncoding,
	#[error("Administrator permission is required")]
	AdminPermissionRequired,
	#[error("Audio file could not be opened")]
	AudioFileIO,
	#[error("Authentication is required")]
	AuthenticationRequired,
	#[error("Could not encode Branca token")]
	BrancaTokenEncoding,
	#[error("Native Database error:\n\n{0}")]
	NativeDatabase(Box<native_db::db_type::Error>),
	#[error("Directory not found: {0}")]
	DirectoryNotFound(PathBuf),
	#[error("Artist not found")]
	ArtistNotFound,
	#[error("Album not found")]
	AlbumNotFound,
	#[error("Genre not found")]
	GenreNotFound,
	#[error("Song not found")]
	SongNotFound,
	#[error("DDNS update query failed with HTTP status {0}")]
	DDNSUpdateRejected(u16),
	#[error("DDNS update query failed to complete: `{0}`")]
	DDNSUpdate(String),
	#[error("Cannot delete your own account")]
	DeletingOwnAccount,
	#[error("Username already exists")]
	DuplicateUsername,
	#[error("EmbeddedArtworkNotFound")]
	EmbeddedArtworkNotFound,
	#[error("EmptyUsername")]
	EmptyUsername,
	#[error("EmptyPassword")]
	EmptyPassword,
	#[error("Incorrect Credentials")]
	IncorrectCredentials,
	#[error("Internal server error")]
	Internal,
	#[error("Could not parse album art pattern")]
	InvalidAlbumArtPattern,
	#[error("Could not parse DDNS update URL")]
	InvalidDDNSURL,
	#[error("File I/O error for `{0}`:\n\n{1}")]
	Io(PathBuf, std::io::Error),
	#[error("HTTP multipart decoding error")]
	MultipartError(String, u16),
	#[error("Cannot remove your own admin privilege")]
	OwnAdminPrivilegeRemoval,
	#[error("Could not hash password")]
	PasswordHashing,
	#[error("Playlist not found")]
	PlaylistNotFound,
	#[error("Playlist export error")]
	PlaylistExportError,
	#[error("Playlist import error")]
	PlaylistImportError,
	#[error("Text encoding error in playlist file `{0}` (must be UTF-8)")]
	InvalidPlaylistTextEncoding(String),
	#[error("Could not parse search query")]
	SearchQueryParse,
	#[error("Could not decode thumbnail from flac file `{0}`:\n\n{1}")]
	ThumbnailFlacDecoding(PathBuf, metaflac::Error),
	#[error("Thumbnail file could not be opened")]
	ThumbnailFileIO,
	#[error("Could not decode thumbnail from ID3 tag in `{0}`:\n\n{1}")]
	ThumbnailId3Decoding(PathBuf, id3::Error),
	#[error("Could not decode image thumbnail in `{0}`:\n\n{1}")]
	ThumbnailImageDecoding(PathBuf, image::error::ImageError),
	#[error("Could not decode thumbnail from mp4 file `{0}`:\n\n{1}")]
	ThumbnailMp4Decoding(PathBuf, mp4ameta::Error),
	#[error("Unsupported thumbnail format: `{0}`")]
	UnsupportedThumbnailFormat(&'static str),
	#[error("Audio decoding error: `{0}`")]
	AudioDecoding(symphonia::core::errors::Error),
	#[error("Empty audio file: `{0}`")]
	AudioEmpty(PathBuf),
	#[error("User not found")]
	UserNotFound,
	#[error("Invalid virtual path: `{0}`")]
	InvalidVirtualPath(PathBuf),
	#[error("Could not map virtual->real file path: `{0}`")]
	VirtualPathNotMounted(PathBuf),
	#[error("Could not map real->virtual file path: `{0}`")]
	RealPathNotMounted(PathBuf),
}

impl From<app::Error> for APIError {
	fn from(error: app::Error) -> APIError {
		match error {
			app::Error::ThreadPoolBuilder(_) => APIError::Internal,
			app::Error::ThreadJoining(_) => APIError::Internal,

			app::Error::Io(p, e) => APIError::Io(p, e),
			app::Error::InvalidDirectory(_) => APIError::Internal,
			app::Error::FileWatch(_) => APIError::Internal,
			app::Error::Ape(_) => APIError::Internal,
			app::Error::Id3(p, e) => APIError::ThumbnailId3Decoding(p, e),
			app::Error::Metaflac(p, e) => APIError::ThumbnailFlacDecoding(p, e),
			app::Error::Mp4aMeta(p, e) => APIError::ThumbnailMp4Decoding(p, e),
			app::Error::Opus(_) => APIError::Internal,
			app::Error::Vorbis(_) => APIError::Internal,
			app::Error::VorbisCommentNotFoundInFlacFile => APIError::Internal,
			app::Error::Image(p, e) => APIError::ThumbnailImageDecoding(p, e),
			app::Error::UnsupportedFormat(f) => APIError::UnsupportedThumbnailFormat(f),

			app::Error::MediaEmpty(p) => APIError::AudioEmpty(p),
			app::Error::MediaDecode(e) => APIError::AudioDecoding(e),
			app::Error::MediaDecoder(e) => APIError::AudioDecoding(e),
			app::Error::MediaPacket(e) => APIError::AudioDecoding(e),
			app::Error::MediaProbe(e) => APIError::AudioDecoding(e),

			app::Error::PeaksSerialization(_) => APIError::Internal,
			app::Error::PeaksDeserialization(_) => APIError::Internal,

			app::Error::NativeDatabaseCreation(_) => APIError::Internal,
			app::Error::NativeDatabase(e) => APIError::NativeDatabase(e),

			app::Error::DDNSUpdateRejected(s) => APIError::DDNSUpdateRejected(s),
			app::Error::DDNSUpdate(e) => APIError::DDNSUpdate(e),

			app::Error::AuthenticationSecretNotFound => APIError::Internal,
			app::Error::AuthenticationSecretInvalid => APIError::Internal,
			app::Error::MiscSettingsNotFound => APIError::Internal,
			app::Error::DDNSUpdateURLInvalid => APIError::InvalidDDNSURL,
			app::Error::IndexAlbumArtPatternInvalid => APIError::InvalidAlbumArtPattern,

			app::Error::ConfigDeserialization(_) => APIError::Internal,
			app::Error::ConfigSerialization(_) => APIError::Internal,
			app::Error::IndexDeserialization => APIError::Internal,
			app::Error::IndexSerialization => APIError::Internal,

			app::Error::InvalidVirtualPath(p) => APIError::InvalidVirtualPath(p),
			app::Error::VirtualPathNotMounted(p) => APIError::VirtualPathNotMounted(p),
			app::Error::RealPathNotMounted(p) => APIError::RealPathNotMounted(p),
			app::Error::UserNotFound => APIError::UserNotFound,
			app::Error::DirectoryNotFound(d) => APIError::DirectoryNotFound(d),
			app::Error::ArtistNotFound => APIError::ArtistNotFound,
			app::Error::AlbumNotFound => APIError::AlbumNotFound,
			app::Error::GenreNotFound => APIError::GenreNotFound,
			app::Error::SongNotFound => APIError::SongNotFound,
			app::Error::PlaylistNotFound => APIError::PlaylistNotFound,
			app::Error::PlaylistExportZip => APIError::PlaylistExportError,
			app::Error::PlaylistImportZip => APIError::PlaylistImportError,
			app::Error::InvalidPlaylistTextEncoding(s) => APIError::InvalidPlaylistTextEncoding(s),
			app::Error::SearchQueryParse => APIError::SearchQueryParse,
			app::Error::EmbeddedArtworkNotFound(_) => APIError::EmbeddedArtworkNotFound,

			app::Error::DuplicateUsername => APIError::DuplicateUsername,
			app::Error::EmptyUsername => APIError::EmptyUsername,
			app::Error::EmptyPassword => APIError::EmptyPassword,
			app::Error::IncorrectUsername => APIError::IncorrectCredentials,
			app::Error::IncorrectPassword => APIError::IncorrectCredentials,
			app::Error::InvalidAuthToken => APIError::IncorrectCredentials,
			app::Error::InvalidatedAuthToken => APIError::IncorrectCredentials,
			app::Error::IncorrectAuthorizationScope => APIError::IncorrectCredentials,
			app::Error::PasswordHashing => APIError::PasswordHashing,
			app::Error::AuthorizationTokenEncoding => APIError::AuthorizationTokenEncoding,
			app::Error::BrancaTokenEncoding => APIError::BrancaTokenEncoding,
		}
	}
}
