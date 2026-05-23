#[derive(Clone, Debug)]
pub struct Config {
    pub database_url: String,
    pub jwt_secret: String,
    pub host: String,
    pub port: u16,
}

impl Config {
    pub fn from_env() -> Result<Self, envy::Error> {
        dotenvy::dotenv().ok();

        #[derive(serde::Deserialize)]
        struct EnvConfig {
            #[serde(default = "default_database_url")]
            database_url: String,
            #[serde(default = "default_jwt_secret")]
            jwt_secret: String,
            #[serde(default = "default_host")]
            host: String,
            #[serde(default = "default_port")]
            port: u16,
        }

        fn default_database_url() -> String {
            "postgres://sspanel:sspanel@localhost:5432/sspanel".into()
        }
        fn default_jwt_secret() -> String { "dev-secret-change-me".into() }
        fn default_host() -> String { "0.0.0.0".into() }
        fn default_port() -> u16 { 3000 }

        let env = envy::from_env::<EnvConfig>()?;

        Ok(Config {
            database_url: env.database_url,
            jwt_secret: env.jwt_secret,
            host: env.host,
            port: env.port,
        })
    }
}
