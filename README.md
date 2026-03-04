# rust-web-scraper
## Rust Web Scraper

Este projeto é um web scraper simples escrito em Rust que extrai os dez primeiros títulos dos resultados de busca do Bing com base em uma consulta fornecida pelo usuário. Os resultados são então formatados em JSON.

> Projeto de estudo pessoal, desenvolvido exclusivamente para aprendizado e prática de arquitetura/boas práticas de backend.

## Estrutura do Projeto

```
rust-web-scraper
├── src
│   ├── main.rs        # Ponto de entrada do aplicativo
│   ├── scraper.rs     # Contains the Scraper struct and methods for web scraping
│   └── utils.rs       # Contém a estrutura Scraper e os métodos para extração de dados da web.
├── Cargo.toml         # Configuração e dependências do projeto
└── README.md          # Documentação do projeto
```

## Depedencias

Este projeto requer as seguintes dependências:

- `reqwest`: For making HTTP requests.
- `scraper`: For parsing HTML and extracting data.

Você pode adicionar essas dependências ao seu arquivo `Cargo.toml`.

## Como rodar

1. Clone o repositório:
   ```
   git clone <repository-url>
   cd rust-web-scraper
   ```

2. Certifique-se de ter o Rust instalado. Caso contrário, você pode instalá-lo a partir de [rust-lang.org](https://www.rust-lang.org/).

3. Construa o projeto:
   ```
   cargo build
   ```

4. Execute o aplicativo:
   ```
   cargo run
   ```

5. Quando solicitado, insira sua consulta de pesquisa. O programa coletará os títulos e os exibirá em formato JSON.

## Example

```
Digite o termo de pesquisa: Programação em Rust
```

Saida:
```json
{
  "titles": [
    "Title 1",
    "Title 2",
    "Title 3",
    "Title 4",
    "Title 5",
    "Title 6",
    "Title 7",
    "Title 8",
    "Title 9",
    "Title 10"
  ]
}
```
