use std::sync::Arc;

use futures::StreamExt;
use hf_hub::api::tokio::{ApiError, Progress};
use indicatif::{MultiProgress, ProgressBar};

#[derive(Debug, Clone)]
struct FileDownload {
    progress: ProgressBar,
    filepath: Arc<String>,
    main: Option<ProgressBar>,
}

impl FileDownload {
    pub fn new(filepath: impl Into<String>) -> Self {
        let progress = ProgressBar::new(100).with_finish(indicatif::ProgressFinish::Abandon);
        Self {
            progress,
            filepath: Arc::new(filepath.into()),
            main: None,
        }
    }

    pub fn add(mut self, parent: &MultiProgress, main_progress: ProgressBar) -> Self {
        self.progress = parent.add(self.progress);
        self.main = Some(main_progress);
        self
    }
}

impl Progress for FileDownload {
    async fn init(&mut self, size: usize, filename: &str) {
        <ProgressBar as Progress>::init(&mut self.progress, size, filename).await;
    }

    async fn update(&mut self, size: usize) {
        <ProgressBar as Progress>::update(&mut self.progress, size).await;
    }

    async fn finish(&mut self) {
        <ProgressBar as Progress>::finish(&mut self.progress).await;
        if let Some(ref main) = self.main {
            main.inc(1)
        }
    }
}

async fn download() {
        let api = hf_hub::api::tokio::ApiBuilder::new().build().unwrap();
        let api = Arc::new(api);
        let dataset = Arc::new(api.dataset("smolagents/aguvis-stage-2".to_owned()));

        let info = dataset.info().await.unwrap();
        let hf_hub::api::RepoInfo { siblings, .. } = info;
        let files: Vec<_> = siblings
            .into_iter()
            .filter(|item| item.rfilename.starts_with("aitw-l1/train"))
            .collect();
        println!("{:#?}", files);

        /* let progress = indicatif::ProgressBar::new(100);
        for index in 0..100 {
            std::thread::sleep(std::time::Duration::from_millis(100));
            progress.inc(1);
        }
        progress.finish(); */

        let multi = indicatif::MultiProgress::new();
        let main = multi.add(
            ProgressBar::new(files.len() as u64).with_finish(indicatif::ProgressFinish::Abandon),
        );
        main.tick();

        let result = futures::stream::iter(files)
            .map(|file| {
                let dataset = dataset.clone();
                let multi = multi.clone();
                let main = main.clone();

                async move {
                    let download =
                        FileDownload::new(file.rfilename.clone()).add(&multi, main.clone());
                    for i in 0..5 {
                        //dataset.get("")
                        let filepath = match dataset
                            .download_with_progress(&file.rfilename, download.clone())
                            .await
                        {
                            Ok(filepath) => filepath,
                            Err(ApiError::RequestError(e)) => {
                                if i < (0..5).len() {
                                    tokio::time::sleep(std::time::Duration::from_millis(500)).await;
                                    continue;
                                } else {
                                    download.progress.println(e.to_string());
                                    break;
                                }
                            }
                            Err(e) => {
                                download.progress.println(format!("{e:?}")); //e.to_string()
                                break;
                            }
                        };

                        let size = tokio::fs::metadata(&filepath).await.unwrap().len();
                        multi
                            .println(format!("{} {size}", filepath.display()))
                            .unwrap();
                        break;
                    }
                }
            })
            .buffered(2)
            .collect::<Vec<_>>()
            .await;
}
