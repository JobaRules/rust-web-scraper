pub struct Scraper {
    base_url: String,
}

impl Scraper {
    pub fn new() -> Self {
        Scraper {
            base_url: String::from("https://www.bing.com/search?q="),
        }
    }

    // Esta função busca os títulos das páginas de resultados de pesquisa do Bing.
    pub async fn fetch_titles(
        &self,
        query: &str,
    ) -> Result<Vec<String>, Box<dyn std::error::Error>> {
        let url = format!("{}{}", self.base_url, query);
        // Faz a requisição HTTP e obtém o conteúdo da página.
        let response = reqwest::get(&url).await?.text().await?;
        let document = scraper::Html::parse_document(&response);
        let selector = scraper::Selector::parse("h2").unwrap();

        let mut titles = Vec::new();
        for title in document.select(&selector).take(10) {
            if let Some(text) = title.text().next() {
                titles.push(text.to_string());
            }
        }

        Ok(titles)
    }
}
