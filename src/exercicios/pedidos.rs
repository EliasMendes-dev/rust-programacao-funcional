struct Pedido {
    nome_cliente: String,
    valor: f32,
    entregue: bool,
}

fn pedido_entregue(pedido: &Pedido) -> bool {
    pedido.entregue
}

pub fn rust_exemplo_1_abordagem_imperativa() {
    let pedidos = vec![
        Pedido {
            nome_cliente: String::from("Alice"),
            valor: 150.0,
            entregue: true,
        },
        Pedido {
            nome_cliente: String::from("Bob"),
            valor: 250.0,
            entregue: false,
        },
        Pedido {
            nome_cliente: String::from("Carol"),
            valor: 100.0,
            entregue: true,
        },
    ];

    let mut valor_total = 0.0;

    for pedido in pedidos {
        let _nome_cliente = &pedido.nome_cliente;
        if pedido.entregue {
            valor_total += pedido.valor;
        }
    }

    println!("O valor total dos pedidos entregues é: {:.2}", valor_total);
}

pub fn rust_exemplo_2_abordagem_funcional() {
    let pedidos = vec![
        Pedido {
            nome_cliente: String::from("Alice"),
            valor: 150.0,
            entregue: true,
        },
        Pedido {
            nome_cliente: String::from("Bob"),
            valor: 250.0,
            entregue: false,
        },
        Pedido {
            nome_cliente: String::from("Carol"),
            valor: 100.0,
            entregue: true,
        },
    ];

    let valor_total: f32 = pedidos
        .iter()
        .inspect(|pedido| {
            let _nome_cliente = &pedido.nome_cliente;
        })
        .filter(|pedido| pedido_entregue(pedido))
        .map(|pedido| pedido.valor)
        .sum();

    println!("O valor total dos pedidos entregues é: {:.2}", valor_total);
}