use crate::Error;
use crate::cache::WebCache;
use file_storage::{FilePath, FolderPath};
use web_url::WebUrl;

impl WebCache {
    //! Write

    /// Overwrites the cached `data` for the `url` in every configured root folder.
    pub fn write(&self, url: &WebUrl, data: &[u8]) -> Result<(), Error> {
        for root in self.roots() {
            self.write_root(url, data, root)?;
        }
        Ok(())
    }

    /// Overwrites the cached `data` for the `url` in the `root` folder.
    pub(super) fn write_root(
        &self,
        url: &WebUrl,
        data: &[u8],
        root: &FolderPath,
    ) -> Result<(), Error> {
        let file: FilePath = self.file_path(url, root)?;
        file.delete()?;
        file.write_data_if_not_exists(data)?;
        Ok(())
    }
}
