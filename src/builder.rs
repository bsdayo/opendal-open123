use crate::backend::Open123Backend;
use crate::core::{Open123Core, Open123State};
use opendal::raw::{Access, AccessorInfo};
use opendal::{Builder, Capability, Configurator, Error, ErrorKind, Scheme};
use serde::{Deserialize, Serialize};

#[derive(Default, Clone, Debug, Serialize, Deserialize)]
pub struct Open123Config {
    pub client_id: Option<String>,
    pub client_secret: Option<String>,
}

impl Configurator for Open123Config {
    type Builder = Open123Builder;

    fn into_builder(self) -> Self::Builder {
        Open123Builder { config: self }
    }
}

#[derive(Default)]
pub struct Open123Builder {
    pub config: Open123Config,
}

impl Open123Builder {
    pub fn client_id(mut self, client_id: &str) -> Self {
        self.config.client_id = Some(client_id.to_string());
        self
    }

    pub fn client_secret(mut self, client_secret: &str) -> Self {
        self.config.client_secret = Some(client_secret.to_string());
        self
    }
}

impl Builder for Open123Builder {
    const SCHEME: Scheme = Scheme::Custom("open123");
    type Config = Open123Config;

    fn build(self) -> opendal::Result<impl Access, Error> {
        if self.config.client_secret.is_none() || self.config.client_id.is_none() {
            return Err(Error::new(
                ErrorKind::ConfigInvalid,
                "client_id and client_secret are both required",
            ));
        }

        Ok(Open123Backend {
            core: Open123Core {
                config: self.config,
                state: Open123State::default(),
                info: {
                    let info = AccessorInfo::default();
                    info.set_scheme(Self::SCHEME)
                        .set_native_capability(Capability {
                            ..Default::default()
                        });
                    info.into()
                },
            },
        })
    }
}
