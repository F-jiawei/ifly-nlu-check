use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct Config {
    pub ws: WsConfig,
}

#[derive(Debug, Deserialize)]
pub struct WsConfig {
    pub llm_url: String,
    pub tradition_url: String,
    pub clients: Vec<WsClient>,
}

#[derive(Debug, Deserialize)]
pub struct WsClient {
    pub model: String,
    pub appid: String,
    pub api_key: String,
    pub secret: String,
}

#[cfg(test)]
mod test{
    use std::fs;

    use crate::config::Config;

    
    #[test]
    pub fn config_test(){
        let content = fs::read_to_string("app.toml").unwrap();
        let config = toml::from_str::<Config>(&content).unwrap();
        for client in &config.ws.clients {
            println!("model: {},appid:{}, llm_url: {}", client.model, client.appid,config.ws.llm_url);
        } 
        
    }
}
