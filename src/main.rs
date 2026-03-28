use std::collections::HashMap;

// Estrutura que representa o Produto no catálogo da MegaStore
#[derive(Debug, Clone)]
struct Produto {
    id: u32,
    nome: String,
    marca: String,
    categoria: String,
    preco: f64,
}

fn main() {
    // Criando a Tabela Hash (HashMap) para indexação rápida O(1)
    // A chave será o nome do produto em minúsculas para facilitar a busca
    let mut catalogo: HashMap<String, Produto> = HashMap::new();

    // Simulando a adição de produtos ao sistema
    let p1 = Produto {
        id: 101,
        nome: String::from("Teclado Mecanico RGB"),
        marca: String::from("MegaTech"),
        categoria: String::from("Perifericos"),
        preco: 250.00,
    };

    // Indexando o produto
    catalogo.insert(p1.nome.to_lowercase(), p1);

    println!("--- SISTEMA DE BUSCA MEGASTORE ATIVADO ---");

    // Simulação de busca rápida solicitada no desafio
    let termo_de_busca = "teclado mecanico rgb";
    
    match catalogo.get(&termo_de_busca.to_string()) {
        Some(produto) => {
            println!("\n[Sucesso] Produto encontrado em milissegundos:");
            println!("ID: {} | Nome: {} | Preço: R${:.2}", produto.id, produto.nome, produto.preco);
        },
        None => println!("\n[Erro] Produto não encontrado no catálogo."),
    }
}