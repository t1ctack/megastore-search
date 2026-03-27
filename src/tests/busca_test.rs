use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq)]
struct Produto {
    id: u32,
    nome: String,
    categoria: String,
}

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

#[test]
fn teste_busca_por_nome() {
    let produto = Produto {
        id: 1,
        nome: String::from("Notebook"),
        categoria: String::from("Eletrônicos"),
    };

    let mut indice: HashMap<String, Vec<Produto>> = HashMap::new();
    indice.insert(String::from("Notebook"), vec![produto.clone()]);

    let resultado = buscar_produto(&indice, "Notebook");

    assert_eq!(resultado.len(), 1);
}

#[test]
fn teste_busca_por_categoria() {
    let produtos = vec![
        Produto {
            id: 1,
            nome: String::from("Notebook"),
            categoria: String::from("Eletrônicos"),
        },
        Produto {
            id: 2,
            nome: String::from("Camisa"),
            categoria: String::from("Vestuário"),
        },
    ];

    let resultado = buscar_por_categoria(&produtos, "Eletrônicos");

    assert_eq!(resultado.len(), 1);
}