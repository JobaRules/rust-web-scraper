mod scraper;
use crate::scraper::Scraper;
use serde_json::json;
use std::error::Error;
use std::io;

#[tokio::main] // tokio ou o async-std
async fn main() -> Result<(), Box<dyn Error>> {
    let mut query = String::new();
    println!("Insira sua consulta de pesquisa:");
    io::stdin().read_line(&mut query)?;
    let query = query.trim();

    // Cria uma instância do scraper e busca os títulos.
    let scraper = Scraper::new();
    // Faz a requisição HTTP e obtém o conteúdo da página.
    let titles = scraper.fetch_titles(query).await?;

    // Converte os títulos para JSON e imprime o resultado.
    let json_result = json!(titles);
    println!("{}", json_result.to_string());

    Ok(())
}
