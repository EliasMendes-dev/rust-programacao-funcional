# Rust e Programação Funcional

Este repositório reúne exercícios em Rust para praticar programação funcional com exemplos simples, diretos e próximos da realidade do código.

Os exercícios foram separados em módulos dentro de `src/exercicios/`, e o `main.rs` pode chamar os exemplos em ordem. Se quiser desativar algum trecho, basta envolver a chamada em `if false { ... }`.

## Programação funcional

Programação funcional é um estilo de programação que privilegia funções puras, imutabilidade, composição de funções e uso de expressões para produzir valores.

Em Rust, isso aparece bastante com `iter()`, `map`, `filter`, `sum`, closures e funções de alta ordem.

Exemplo:

```rust
let pedidos = vec![1, 2, 3, 4];
let soma: i32 = pedidos
    .iter()
    .filter(|valor| **valor % 2 == 0)
    .map(|valor| *valor)
    .sum();
```

## Diferença de código imperativo e código funcional

No código imperativo, você descreve passo a passo como a solução deve acontecer. No código funcional, você descreve o que quer obter, usando operações sobre coleções e funções menores.

No projeto, isso aparece no exemplo de pedidos:

```rust
// Imperativo
let mut valor_total = 0.0;

for pedido in pedidos {
    if pedido.entregue {
        valor_total += pedido.valor;
    }
}

// Funcional
let valor_total: f32 = pedidos
    .iter()
    .filter(|pedido| pedido_entregue(pedido))
    .map(|pedido| pedido.valor)
    .sum();
```

## Closure

Closure é uma função anônima que pode capturar variáveis do ambiente onde foi criada.

No exemplo do código, a closure usa `x` de fora do bloco:

```rust
let x = 4;
let exemplo_closure = |parametro| parametro + x;

println!("{}", exemplo_closure(6));
```

Outro exemplo é uma closure que compara um valor com `x`:

```rust
let igual_a_x = |z| z == x;
println!("{}", igual_a_x(4));
```

## Função de Alta Ordem e Closure

Uma função de alta ordem é uma função que recebe outra função ou retorna uma função.

No projeto, a função `soma` retorna uma closure que usa o resultado da soma internamente:

```rust
fn soma(x: i32, y: i32) -> impl Fn(i32) -> i32 {
    let resultado = x + y;
    move |multiplicador| resultado * multiplicador
}

let resultado_soma = soma(5, 3);
println!("{}", resultado_soma(2));
```

## Chamando resultado de uma função de alta ordem várias vezes

Quando uma função retorna uma closure, você pode guardar o resultado e chamá-lo quantas vezes quiser.

No exemplo com `cria_somador`, a closure retornada permanece disponível para uso repetido:

```rust
fn cria_somador(x: i32) -> Box<dyn Fn(i32) -> i32> {
    Box::new(move |y| x + y)
}

let somador_10 = cria_somador(10);
println!("10 + 5 = {}", somador_10(5));
println!("10 + 10 = {}", somador_10(10));
println!("10 + 30 = {}", somador_10(30));
```

## Utilizando programação funcional para descontos sobre salário

Esse tema mostra como quebrar um cálculo em pequenas funções puras e reaproveitáveis.

No código, o salário bruto recebe descontos separados para saúde, dentário e refeição:

```rust
fn desconto_plano_saude(salario: f64) -> f64 {
    salario * 0.10
}

fn desconto_plano_dentario(salario: f64) -> f64 {
    salario * 0.05
}

fn desconto_vale_refeicao(salario: f64) -> f64 {
    salario * 0.03
}
```

Depois, os descontos são combinados para chegar ao salário líquido:

```rust
let salario_liquido = salario_bruto
    - desconto_plano_saude(salario_bruto)
    - desconto_plano_dentario(salario_bruto)
    - desconto_vale_refeicao(salario_bruto);
```

Também há versões com closures e com função de alta ordem para mostrar abordagens diferentes.

## Estrutura de funções decorativas

Funções decorativas são funções usadas como pequenas camadas de transformação, deixando o fluxo mais legível e modular.

No exemplo de salário com struct, cada método aplica um desconto e retorna `self`, permitindo encadear chamadas:

```rust
let salario_liquido = CalculadoraSalario::new(5000.0)
    .desconto_plano_saude()
    .desconto_plano_dentario()
    .desconto_vale_refeicao()
    .valor();
```

Esse padrão facilita leitura e composição de passos pequenos.

## Recursividade em programação funcional

Recursividade é quando uma função chama a si mesma para resolver um problema menor até atingir uma condição de parada.

No projeto há um exemplo de soma recursiva:

```rust
fn soma_recursiva(n: i32) -> i32 {
    if n == 0 {
        0
    } else {
        n + soma_recursiva(n - 1)
    }
}
```

Também existe a comparação com a versão imperativa usando `for`.

## Pattern Matching

Pattern matching é um dos recursos mais fortes do Rust para lidar com diferentes possibilidades de forma clara.

No exemplo do semáforo, um `enum` é combinado com `match` para decidir a ação:

```rust
enum Semafaro {
    Verde,
    Amarelo,
    Vermelho,
}

fn acao(semafaro: Semafaro) {
    match semafaro {
        Semafaro::Verde => println!("Siga"),
        Semafaro::Amarelo => println!("Atenção"),
        Semafaro::Vermelho => println!("Pare"),
    }
}
```

## Como executar

1. Abra `src/main.rs`.
2. Deixe `true` apenas nos exercícios que deseja executar.
3. Rode o projeto com:

```bash
cargo run
```

## Organização do projeto

```text
src/
  main.rs
  exercicios/
    closures.rs
    pedidos.rs
    pattern_matching.rs
    recursao.rs
    salario.rs
```

## Observação

Os exemplos foram escritos com foco didático. A ideia é facilitar a comparação entre estilos e ajudar na prática dos conceitos em Rust.