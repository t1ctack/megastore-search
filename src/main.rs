use std::collections::HashMap;
use std::io;

#[cfg(test)]
#[path = "tests/busca_test.rs"]
mod busca_test;

#[derive(Debug, Clone, PartialEq)]
struct Produto {
    id: u32,
    nome: String,
    categoria: String,
}

// 🔥 Agora retorna Vec<Produto> (sem lifetime)
fn buscar_produto(indice: &HashMap<String, Vec<Produto>>, nome: &str) -> Vec<Produto> {
    match indice.get(nome) {
        Some(produtos) => produtos.clone(),
        None => Vec::new(),
    }
}

fn buscar_por_categoria(produtos: &Vec<Produto>, categoria: &str) -> Vec<Produto> {
    produtos
        .iter()
        .filter(|p| p.categoria.to_lowercase() == categoria.to_lowercase())
        .cloned()
        .collect()
}

fn main() {
    println!("Sistema de busca iniciado!");

    let produtos = vec![
        Produto {
            id: 1,
            nome: String::from("Notebook"),
            categoria: String::from("Eletrônicos"),
        },
        Produto {
            id: 2,
            nome: String::from("Notebook"),
            categoria: String::from("Informática"),
        },
        Produto {
            id: 3,
            nome: String::from("Camisa"),
            categoria: String::from("Vestuário"),
        },
    ];

    let mut indice: HashMap<String, Vec<Produto>> = HashMap::new();

    for produto in &produtos {
        indice
            .entry(produto.nome.clone())
            .or_insert(Vec::new())
            .push(produto.clone());
    }

    // Busca por nome
    println!("\nDigite o nome do produto:");
    let mut busca_nome = String::new();

    io::stdin()
        .read_line(&mut busca_nome)
        .expect("Erro ao ler entrada");

    let busca_nome = busca_nome.trim();

    let resultados_nome = buscar_produto(&indice, busca_nome);

    if resultados_nome.is_empty() {
        println!("Nenhum produto encontrado por nome.");
    } else {
        println!("\nResultados por nome:");
        for p in resultados_nome {
            println!("{:?}", p);
        }
    }

    // Busca por categoria
    println!("\nDigite a categoria:");
    let mut busca_categoria = String::new();

    io::stdin()
        .read_line(&mut busca_categoria)
        .expect("Erro ao ler entrada");

    let busca_categoria = busca_categoria.trim();

    let resultados = buscar_por_categoria(&produtos, busca_categoria);

    if resultados.is_empty() {
        println!("Nenhum produto encontrado na categoria.");
    } else {
        println!("\nResultados por categoria:");
        for p in resultados {
            println!("{:?}", p);
        }
    }
}