use http::Method;

#[derive(Debug, Clone, Copy, Default, derive_more::Display)]
pub enum AudienceMood {
    #[display("😵‍💫 Consfused")]
    Consfused,

    #[display("🤨 Curious")]
    Curious,

    #[display("🤩 Wow!")]
    Wowed,

    #[display("🥱 Sleepy")]
    #[default]
    Sleepy,
}

impl From<Method> for AudienceMood {
    fn from(value: Method) -> Self {
        match value {
            Method::GET => Self::Curious,
            Method::PUT | Method::POST => Self::Wowed,
            Method::DELETE => Self::Consfused,
            _ => Self::default(),
        }
    }
}
