use super::*;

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
