If `download` is always supposed to download the whole file,
I would want to implement a version of `get` which allows to configure the progress.
The behavior I want is that I can get the files if they have to be downloaded or not, but no unnecessary downloads.

```rust
pub async fn get(&self, filename: &str) -> Result<PathBuf, ApiError> {
    if self.api.progress {
        self.get_with_progress(filename, ProgressBar::new(0))
            .await
    } else {
        self.get_with_progress(filename, ()).await
    }
}

pub async fn get_with_progress<P: Progress + Clone + Send + Sync + 'static>(
    &self,
    filename: &str,
    mut progress: P,
) -> Result<PathBuf, ApiError> {
    if let Some(path) = self.api.cache.repo(self.repo.clone()).get(filename) {
        Ok(path)
    } else {
        self.download_with_progress(filename, progress).await
    }
}
```
