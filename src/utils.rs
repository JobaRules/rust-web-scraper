// Este arquivo contém funções utilitárias para o web scraper.
use serde_json::json;

// Esta função converte uma lista de títulos em um formato JSON.
pub fn to_json(titles: Vec<String>) -> String {
    json!({ "titles": titles }).to_string()
}
