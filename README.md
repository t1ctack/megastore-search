# MegaStore Search

Busca em catálogo de produtos, por nome e por categoria, feita em **Rust**. Projeto acadêmico da UniFECAF.

## Como funciona

- **Por nome:** um índice em `HashMap` leva do nome direto à lista de produtos, em tempo médio O(1).
- **Por categoria:** percorre o catálogo e compara sem diferenciar maiúsculas de minúsculas, em O(n).

## Como executar

```bash
git clone https://github.com/t1ctack/megastore-search.git
cd megastore-search
cargo run
```

Para rodar os testes, use `cargo test`.

O programa pede um nome e depois uma categoria. O catálogo de exemplo tem `Notebook` e `Camisa`, nas categorias `Eletrônicos`, `Informática` e `Vestuário`.

## Organização

| Arquivo | O que tem |
|---|---|
| `src/main.rs` | Estrutura `Produto`, índice, funções de busca e entrada pelo terminal |
| `src/tests/busca_test.rs` | Casos de teste das duas buscas |
