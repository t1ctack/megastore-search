# Sistema de Busca Otimizado para Catálogo de Produtos - MegaStore

## 📌 Descrição do Projeto
Este projeto implementa um sistema de busca otimizado para um catálogo de produtos utilizando a linguagem Rust. O objetivo é melhorar a eficiência das buscas em grandes volumes de dados, proporcionando resultados rápidos e precisos.

## 🚀 Tecnologias Utilizadas
- Rust
- HashMap (estrutura de dados)
- Cargo (gerenciador de pacotes e build)

## ⚙️ Como Executar o Projeto

1. Clone o repositório: https://github.com/t1ctack/megastore-search.git
2. Acesse a pasta: cd megastore-search
3. Execute o projeto: cargo run

## 🧪 Como Executar os Testes
cargo test

## 🔍 Exemplos de Uso

O sistema permite buscar produtos por:
- Nome
- Categoria

Exemplo:
- Buscar por "Notebook"
- Buscar por "Eletrônicos"

## 🏗️ Arquitetura do Sistema

O sistema é composto por:
- Estrutura `Produto`
- Índice baseado em `HashMap`
- Funções de busca por nome e categoria

## 📊 Estruturas de Dados e Algoritmos

Foi utilizado:
- **HashMap** para indexação de produtos (busca O(1))
- Vetores (`Vec`) para armazenar listas de produtos

## ⚡ Desempenho e Escalabilidade

O uso de HashMap permite buscas rápidas, mesmo com grandes volumes de dados. A solução é escalável e pode crescer junto com o catálogo da MegaStore.

## 🤝 Contribuições

Projeto acadêmico, sem contribuições externas.

## 📄 Licença

Uso educacional.
