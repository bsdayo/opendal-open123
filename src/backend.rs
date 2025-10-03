use crate::core::Open123Core;
use chrono::{FixedOffset, NaiveDateTime};
use opendal::raw::{Access, AccessorInfo, OpStat, RpStat};
use opendal::{EntryMode, Error, ErrorKind, Metadata, Result};
use std::fmt::Debug;
use std::sync::Arc;

const TZ_ASIA_SHANGHAI: FixedOffset = FixedOffset::east_opt(8 * 3600).unwrap();

#[derive(Clone, Debug)]
pub struct Open123Backend {
    pub core: Open123Core,
}

impl Access for Open123Backend {
    type Reader = ();
    type Writer = ();
    type Lister = ();
    type Deleter = ();

    fn info(&self) -> Arc<AccessorInfo> {
        self.core.info.clone()
    }

    async fn stat(&self, path: &str, _args: OpStat) -> Result<RpStat> {
        let token = self.core.get_or_refresh_access_token().await?;

        let file = self.core.get_file_by_path(path, &token).await?;

        let mode = match file.typ {
            0 => EntryMode::FILE,
            1 => EntryMode::DIR,
            _ => EntryMode::Unknown,
        };
        let mut metadata = Metadata::new(mode)
            .with_content_length(file.size)
            .with_last_modified({
                NaiveDateTime::parse_from_str(file.update_at.as_str(), "%Y-%m-%d %H:%M:%S")
                    .map_err(|_| {
                        Error::new(
                            ErrorKind::Unexpected,
                            format!("invalid time string: {}", file.update_at),
                        )
                    })?
                    .and_local_timezone(TZ_ASIA_SHANGHAI)
                    .unwrap()
                    .to_utc()
            });

        if mode == EntryMode::FILE {
            let md5 = file.etag.clone();
            metadata = metadata.with_etag(file.etag).with_content_md5(md5);
        }

        Ok(RpStat::new(metadata))
    }
}
