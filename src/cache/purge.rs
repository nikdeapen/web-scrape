use crate::Error;
use crate::Error::Storage;
use crate::cache::WebCache;
use address::HostRef;
use file_storage::FolderPath;

impl WebCache {
    //! Purge

    /// Purges the data from the `host` in every configured root folder.
    ///
    /// # Errors
    /// - [Error::Storage] if the files of the `host` cannot be deleted from a root folder.
    pub fn purge(&self, host: HostRef) -> Result<(), Error> {
        for root in self.roots() {
            self.purge_root(root, host)?;
        }
        Ok(())
    }

    /// Purges the data from the `host` in the `root` folder.
    fn purge_root(&self, root: &FolderPath, host: HostRef) -> Result<(), Error> {
        let folder: FolderPath = self.host_path(host, root);
        folder.delete_files().map_err(Storage)
    }
}
