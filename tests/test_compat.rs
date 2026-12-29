#![allow(missing_docs)]

use std::{error::Error, path::PathBuf, sync::Arc};

use zarrs::{array::Array, array_subset::ArraySubset, storage::StoreKey};
use zarrs_filesystem::FilesystemStore;
use zarrs_storage::{ListableStorageTraits, ReadableStorageTraits};
use zarrs_zip::ZipStorageAdapter;

#[test]
fn zarr_python_compat_zip_store() -> Result<(), Box<dyn Error>> {
    let path = PathBuf::from("tests");
    let store = Arc::new(FilesystemStore::new(&path)?);
    let store = Arc::new(ZipStorageAdapter::new(store, StoreKey::new("zarr.zip")?)?);

    let array = Array::open(store, "/foo")?;
    assert_eq!(array.shape(), vec![100, 100]);
    let elements = array.retrieve_array_subset_elements::<u8>(&ArraySubset::new_with_shape(
        array.shape().to_vec(),
    ))?;
    assert_eq!(elements, vec![42u8; 100 * 100]);

    Ok(())
}

// Updating a chunk and an attribute with Python's ZipStore appends
// new records for c/0 and zarr.json without removing the old ones.
#[test]
fn updated_zip_store() -> Result<(), Box<dyn Error>> {
    let files = Arc::new(FilesystemStore::new("tests")?);
    let zip = ZipStorageAdapter::new(files, StoreKey::new("updated.zip")?)?;
    let chunks = [StoreKey::new("c/0")?, StoreKey::new("c/1")?];
    let prefix = "c/".try_into()?;
    assert_eq!(zip.get(&chunks[0])?.unwrap().as_ref(), &[12, 13, 14, 15]);
    assert_eq!(zip.list()?.len(), 3);
    assert_eq!(zip.list_prefix(&prefix)?, chunks);
    assert_eq!(zip.list_dir(&prefix)?.keys(), &chunks);
    assert_eq!(zip.size_prefix(&prefix)?, 8);
    Ok(())
}

#[cfg(feature = "async")]
#[tokio::test]
async fn updated_zip_store_async() -> Result<(), Box<dyn Error>> {
    use zarrs_storage::{
        AsyncListableStorageTraits, AsyncReadableStorageTraits, AsyncWritableStorageTraits,
        store::AsyncMemoryStore,
    };

    let store = Arc::new(AsyncMemoryStore::new());
    let key = StoreKey::new("updated.zip")?;
    store
        .set(&key, include_bytes!("updated.zip").to_vec().into())
        .await?;
    let zip = ZipStorageAdapter::new_async(store, key).await?;
    let prefix = "c/".try_into()?;
    let data = zip.get(&StoreKey::new("c/0")?).await?.unwrap();
    assert_eq!(data.as_ref(), &[12, 13, 14, 15]);
    assert_eq!(zip.list().await?.len(), 3);
    assert_eq!(zip.list_prefix(&prefix).await?.len(), 2);
    assert_eq!(zip.list_dir(&prefix).await?.keys().len(), 2);
    assert_eq!(zip.size_prefix(&prefix).await?, 8);
    Ok(())
}
