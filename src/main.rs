use curl::easy::{Easy2, Handler, InfoType, WriteError};

#[derive(Debug)]
struct Tap {
    count: u32,
}

impl Default for Tap {
    fn default() -> Self {
        Self {
            count: Default::default(),
        }
    }
}

impl Handler for Tap {
    fn debug(&mut self, kind: InfoType, data: &[u8]) {
        self.count += 1;
        log::info!("Step: {}, * {:?}", &self.count, kind);
        match kind {
            InfoType::Text
            | InfoType::HeaderIn
            | InfoType::HeaderOut
            | InfoType::DataIn
            | InfoType::DataOut => {
                log::info!("* {:?}: {}", kind, String::from_utf8_lossy(data));
            }
            InfoType::SslDataIn | InfoType::SslDataOut => {
                log::info!("* {:?}: {}", kind, hex::encode(data));
            }
            _ => unimplemented!(),
        }
    }
    fn write(&mut self, data: &[u8]) -> Result<usize, WriteError> {
        // print!("{}", String::from_utf8_lossy(data));
        Ok(data.len())
    }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    env_logger::init_from_env(env_logger::Env::new().default_filter_or("info"));

    let mut h = Easy2::new(Tap::default());
    h.verbose(true)?; // enables TLS/HTTP debug lines
    h.url("https://sk.arb1.marlin.org/getContractDetails")?;
    h.get(true)?;
    h.perform()?;

    Ok(())
}
