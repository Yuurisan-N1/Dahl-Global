pub const CONFIG_FILE: &str = "config.json";
pub const APIKEY_FILE: &str = "apikey.txt";
pub const SESSION_FILE: &str = "session.json";
pub const PROXY_FILE: &str = "proxy.txt";

pub const RETRY_PAUSE_SECS: u64 = 60;
pub const GRANT_TOKENS: u64 = 100_000_000;
pub const GRANT_ATTEMPTS: usize = 3;

pub const CHAT_MODELS: [&str; 3] = [
    "deepseek-ai/DeepSeek-V4-Flash-0731",
    "MiniMaxAI/MiniMax-M2.7",
    "zai-org/GLM-5.3-Flash",
];
pub const CHAT_PROMPT: &str = "Reply with the single word OK and nothing else";
pub const CHAT_TOKENS: u64 = 1024;
pub const CHAT_ROUNDS: usize = 3;
pub const CHAT_PAUSE_SECS: u64 = 20;

pub const USERNAME_PREFIX: &str = "dhl";
