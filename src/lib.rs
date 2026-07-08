//! # Storage — Universal file storage
//!
//! ## Usage
//! ```rust,no_run
//! use storage::{FileStorage, LocalStorage};
//! use std::sync::Arc;
//!
//! # async fn example() -> Result<(), Box<dyn std::error::Error>> {
//! let storage: Arc<dyn FileStorage> = Arc::new(
//!     LocalStorage::new("./uploads", "http://localhost:3000/uploads")
//! );
//!
//! let path = storage.save(b"image data", "products", "jpg").await?;
//! let url = storage.url(&path).await;
//! // url = "http://localhost:3000/uploads/products/uuid.jpg"
//! # Ok(())
//! # }
//! ```

mod error;
mod local;

pub use error::{Result, StorageError};
pub use local::LocalStorage;

use std::fmt::Debug;

/// Universal file storage trait.
///
/// Implementări:
/// - [`LocalStorage`] — fișiere locale (dev)
/// - GcsStorage — Google Cloud Storage (viitor)
/// - S3Storage — AWS S3 (viitor)
#[async_trait::async_trait]
pub trait FileStorage: Debug + Send + Sync {
    /// Salvează un fișier și returnează calea relativă (ex: `products/uuid.jpg`)
    async fn save(&self, data: &[u8], prefix: &str, ext: &str) -> Result<String>;

    /// URL-ul public complet al fișierului
    async fn url(&self, path: &str) -> String;

    /// Șterge un fișier după cale
    async fn delete(&self, path: &str) -> Result<()>;
}
