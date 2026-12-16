# Memória, ownership e borrowing em Rust

Quando você olha para `values: &[i32]`, leia **“tenho acesso temporário a uma sequência de inteiros que já existe”**. Se a sequência veio de um `Vec<i32>`, o vetor continua dono do buffer. Se veio de um array, os elementos continuam dentro do array. Em ambos os casos, a função recebe a mesma coisa: uma referência à sequência e seu comprimento.

O nome de cada conceito ajuda a localizar a pergunta:

| Conceito | Pergunta que ele responde |
| --- | --- |
| Inicialização | A variável já tem um valor válido? |
| Alocação | De onde veio o espaço para guardar os dados? |
| Ownership (posse) | Quem é responsável pelo valor e pela sua destruição? |
| Move (movimento) | Para onde passou essa responsabilidade? |
| Borrowing (empréstimo) | Quem pode acessar o valor enquanto ele está emprestado? |
| Lifetime (tempo de validade) | Por quanto tempo esse acesso pode ser usado? |
| Mutabilidade | O que se pode modificar por meio desse acesso? |

- [1. Memória, stack e heap](#1-memória-stack-e-heap)
- [2. Vec, capacidade e inicialização](#2-vec-capacidade-e-inicialização)
- [3. Ownership, move, Copy, Clone e drop](#3-ownership-move-copy-clone-e-drop)
- [4. Borrowing e referências](#4-borrowing-e-referências)
- [5. Arrays, slices e strings](#5-arrays-slices-e-strings)
- [6. Entendendo o for e a função sum](#6-entendendo-o-for-e-a-função-sum)
- [7. Lifetimes](#7-lifetimes)
- [8. Escolhendo a assinatura](#8-escolhendo-a-assinatura)
- [9. Compartilhar ownership e mutar por dentro](#9-compartilhar-ownership-e-mutar-por-dentro)
- [10. Diagnóstico, experimentos e leitura](#10-diagnóstico-experimentos-e-leitura)

## 1. Memória, stack e heap

Imagine que uma função está em execução e tem um `i32` local e um `Vec<i32>` com três elementos. O compilador conhece o tamanho do `i32` e do próprio `Vec<i32>`, mesmo que o número de elementos do vetor varie. O vetor guarda informações sobre o buffer onde ficam os elementos.

```text
Variável v, do tipo Vec<i32>           Buffer quando há alocação
┌──────────────────────────┐
│ ponteiro ────────────────┼──────► [10][20][30][espaço livre]
│ len = 3                  │
│ capacity = 4             │
└──────────────────────────┘
```

O desenho mostra uma capacidade possível. A sequência dos campos na caixa é conceitual. O código pode usar a API do vetor sem depender da disposição de seus campos. [Garantias de Vec](https://doc.rust-lang.org/std/vec/struct.Vec.html#guarantees)

- **Stack (pilha).** Uma chamada usa um *stack frame* para informações temporárias da função. Chamadas aninhadas retornam em ordem inversa. Um inteiro local pode ficar na stack ou em um registrador, por exemplo. Uma otimização também pode eliminar a variável.
- **Heap.** O alocador fornece blocos para dados cujo armazenamento é gerenciado dinamicamente. Um buffer de `Vec<i32>` pode crescer e pode sobreviver à função que o criou se ela devolver o vetor.
- **Armazenamento estático.** Alguns dados têm duração que cobre toda a execução. Um literal como `"oi"` fornece um `&'static str` para bytes do literal.

O lugar de um valor depende de como ele é armazenado. Os elementos de `[i32; 3]` ficam dentro do próprio array. Se você colocar esse array dentro de uma `Box` com `Box::new([10, 20, 30])`, o array fica na alocação da caixa. Uma referência ao primeiro elemento pode apontar para qualquer um desses lugares.

### O mesmo problema em C, Python e Rust

Em **C**, um ponteiro contém um endereço e pode ser copiado. Para uma alocação feita com `malloc`, o programa normalmente estabelece quem vai chamar `free`. Depois de `free(p)`, qualquer ponteiro que ainda apontava para aquele bloco perdeu a validade. Ler pelo ponteiro nessas condições tem comportamento indefinido. Liberar duas vezes a mesma alocação também.

```c
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    int *p = malloc(3 * sizeof *p);
    if (p == NULL) {
        return EXIT_FAILURE;
    }
    p[0] = 10;
    p[1] = 20;
    p[2] = 30;

    const int *leitor = p;
    printf("%d\n", leitor[0]);
    free(p);
    return EXIT_SUCCESS;
}
```

Em C, `const int *leitor` impede escrever no inteiro através desse ponteiro. Um outro ponteiro mutável ainda pode escrever, e o tipo de `leitor` por si só não garante quanto tempo o bloco fica válido. [malloc e free](https://man7.org/linux/man-pages/man3/malloc.3.html)

Em **Python**, nomes são ligados a objetos. A atribuição `b = a` permite que os dois nomes acessem o mesmo objeto. `del a` remove a ligação do nome `a`. O objeto continua acessível por `b`.

```python
a = [10, 20]
b = a
b.append(30)
assert a == [10, 20, 30]
assert a is b

del a
assert b == [10, 20, 30]
```

O runtime gerencia a memória dos objetos. CPython usa contagem de referências e um coletor para ciclos. Uma referência comum de Python normalmente mantém seu objeto vivo. Uma referência Rust `&T` depende de um valor já mantido vivo durante o empréstimo. [Modelo de dados do Python](https://docs.python.org/3/reference/datamodel.html)

Em **Rust**, `Vec<T>` carrega a responsabilidade pelo seu buffer, e `&[T]` permite ler os elementos durante um empréstimo. O compilador verifica se eles continuam válidos enquanto a referência pode ser usada.

```rust
let numeros = vec![10, 20, 30];
let leitor = numeros.as_slice();
assert_eq!(leitor[0], 10);
```

## 2. Vec, capacidade e inicialização

A sequência abaixo reúne três operações diferentes.

```rust
let mut numeros: Vec<i32>;         // declaração com tipo
numeros = vec![];                  // inicialização com um vetor vazio
assert_eq!(numeros.len(), 0);
assert_eq!(numeros.capacity(), 0);

numeros.push(10);                  // obtém espaço para guardar o i32
assert_eq!(numeros.len(), 1);
assert!(numeros.capacity() >= 1);
```

Depois da declaração, o compilador sabe o tipo da variável e exige uma inicialização antes da leitura ou de uma chamada como `push`. `vec![]` e `Vec::new()` inicializam um vetor vazio sem alocar um buffer. `let mut numeros = vec![];` junta a declaração e a inicialização. O `!` indica uma chamada de macro.

| Operação | Comprimento depois | Capacidade e memória |
| --- | --- | --- |
| `Vec::<i32>::new()` | 0 | Capacidade zero, sem buffer alocado |
| `Vec::<i32>::with_capacity(8)` | 0 | Reserva espaço para pelo menos 8 elementos |
| `vec![0i32; 8]` | 8 | Cria 8 elementos inicializados com zero |
| `v.push(x)` | Aumenta em 1 | Se o buffer estiver cheio, cresce |
| `v.pop()` | Diminui em 1 se houver elemento | Retorna o último elemento em `Some` ou `None` se vazio |
| `v.clear()` | 0 | Descarta os elementos e mantém a capacidade para reutilização |

`len` diz quantos elementos existem. `capacity` diz quantos cabem no buffer atual. Mesmo com capacidade 8, `v[0]` só é válido quando o comprimento é pelo menos 1. `v.get(0)` retorna `Option<&T>` e permite tratar a ausência sem pânico.

Quando o vetor cresce, o buffer **pode mudar de endereço**. Pense em `realloc` em C. Isso explica por que o Rust impede certos usos de `push` enquanto você ainda pretende usar uma referência a um dos elementos. Para tipos de tamanho zero, como `()`, um vetor pode conter elementos sem alocar espaço para eles. [Capacidade e realocação de Vec](https://doc.rust-lang.org/std/vec/struct.Vec.html#capacity-and-reallocation)

## 3. Ownership, move, Copy, Clone e drop

### Move

Atribuir um `Vec` a outra variável, passá-lo por valor ou devolvê-lo por valor pode transferir sua posse. O conteúdo do buffer pode ficar onde já estava.

```rust
fn adicionar(mut v: Vec<i32>, x: i32) -> Vec<i32> {
    v.push(x);
    v
}

let a = vec![10, 20];
let b = adicionar(a, 30);
assert_eq!(b, [10, 20, 30]);
// Usar a aqui causaria E0382. A posse passou para o parâmetro v.
```

`a` foi movido para `v`, e `v` foi movido para `b` no retorno. O possível crescimento do buffer vem do `push`. A transferência de posse por si só não precisa copiar os elementos.

O mesmo vale para `let b = a;` se `a` for um `String` ou `Vec<T>`. Copiar implicitamente a informação de posse criaria dois responsáveis pela mesma alocação. Rust invalida o uso da origem do movimento e deixa um único dono nesse exemplo. [Ownership no Rust Book](https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html)

### Copy e Clone

| Operação | Exemplo | Efeito |
| --- | --- | --- |
| Move | `let b = a;` com `Vec<i32>` | `b` assume a posse |
| `Copy` | `let b = a;` com `i32` | Os dois nomes ficam usáveis e cada um tem seu inteiro |
| `Clone` | `let b = a.clone();` com `Vec<i32>` | `b` ganha um vetor independente com os mesmos números |
| Copiar uma referência compartilhada | `let b = a;` com `&i32` | As duas referências acessam o mesmo inteiro |
| Clonar um dono compartilhado | `Rc::clone(&a)` | Aumenta a contagem de donos do mesmo valor |

Inteiros, `bool` e referências compartilhadas implementam `Copy`. Arrays e tuplas podem implementar `Copy` quando seus elementos implementam. `&mut T` representa acesso exclusivo, então ficou de fora de `Copy`. `Clone` tem a semântica definida pelo tipo. Por exemplo, clonar um `Vec<Rc<T>>` cria outro vetor e clona os donos compartilhados de cada elemento.

```rust
let a = vec![10, 20];
let mut b = a.clone();
b[0] = 99;
assert_eq!(a[0], 10);
assert_eq!(b[0], 99);
```

Em Python, a analogia mais próxima desse último exemplo é `b = a.copy()` para uma lista de inteiros. A cópia da lista é rasa, então objetos mutáveis aninhados continuam compartilhados. Um `memcpy` em C copia bytes. Se dentro desses bytes houver ponteiros, ele copia os endereços e o gerenciamento das alocações continua sendo responsabilidade do programa.

### Drop e RAII

Ao terminar o escopo normal de um dono local inicializado, Rust destrói seu valor. Para um `Vec<String>`, isso inclui destruir as strings e liberar o buffer do vetor. Se o valor já foi movido, a responsabilidade acompanha o novo dono.

```rust
let texto = String::from("alô");
drop(texto); // drop recebe o String por valor e o destrói
// println!("{texto}"); // erro se descomentar
```

Esse padrão de associar a liberação ao fim da vida de um valor se chama **RAII**. Também serve para recursos como arquivos e guardas de mutex. `drop(&texto)` passaria somente uma referência compartilhada e o `String` continuaria vivo. Destrutores normalmente rodam quando um pânico desenrola a pilha. Com aborto do processo, esse desenrolamento não ocorre. Rust seguro também permite vazamentos, como um ciclo de referências fortes com `Rc`. [Escopos de destruição](https://doc.rust-lang.org/reference/destructors.html)

## 4. Borrowing e referências

### Como ler os símbolos

| Trecho | Como ler |
| --- | --- |
| `let r: &i32 = &x;` | O primeiro `&` descreve o tipo. O segundo cria um empréstimo de `x` |
| `let r: &mut i32 = &mut x;` | Cria acesso exclusivo que permite mudar `x` |
| `*r` | Acessa o valor apontado pela referência |
| `let &n = r;` com `r: &i32` | O padrão `&n` desempacota a referência e copia o inteiro |
| `let mut r = &x;` | O nome `r` pode receber outra referência compartilhada |
| `let r = &mut x;` | Pode escrever em `x` por `*r`, mesmo com o nome `r` imutável |

```rust
let mut x = 10;
let r = &mut x;
*r += 1;
assert_eq!(x, 11);
```

Por padrão, para uma mesma parte dos dados e durante empréstimos que se sobrepõem, você pode ter **várias referências compartilhadas** ou **um acesso exclusivo**. Duas fatias mutáveis que cobrem regiões distintas podem coexistir. Tipos com mutabilidade interior acrescentam formas controladas de alterar dados através de referências compartilhadas.

### Por que o compilador olha para o último uso?

```rust
let mut v = vec![10, 20];
let primeiro = &v[0];
assert_eq!(*primeiro, 10); // último uso do empréstimo
v.push(30);
assert_eq!(v.len(), 3);
```

Agora inverta o `push` e o uso de `primeiro`.

```compile_fail,E0502
let mut v = vec![10, 20];
let primeiro = &v[0];
v.push(30);
assert_eq!(*primeiro, 10);
```

O último uso agora ocorre depois do `push`, que precisa de acesso exclusivo ao vetor e pode realocar o buffer. Mesmo se você tiver reservado espaço suficiente, o empréstimo de `v` exigido pela assinatura de `push` é exclusivo. O compilador consegue encerrar o primeiro empréstimo no último uso do exemplo válido. Essa análise é chamada **non-lexical lifetimes** (NLL). [Referências e empréstimos](https://doc.rust-lang.org/book/ch04-02-references-and-borrowing.html)

Para guardar só o número, copie o `i32` com `let primeiro = v[0];`. Para um elemento `String`, decida se você precisa ler antes do `push`, clonar a string, ou acessar novamente o índice após o `push`. Se quiser dois pedaços mutáveis independentes, `split_at_mut` expressa essa separação:

```rust
let mut numeros = [10, 20, 30, 40];
let (esquerda, direita) = numeros.split_at_mut(2);
esquerda[0] += 1;
direita[0] += 2;
assert_eq!(numeros, [11, 20, 32, 40]);
```

## 5. Arrays, slices e strings

| Tipo | O que representa | Pode mudar o comprimento por esse acesso? |
| --- | --- | --- |
| `[T; N]` | Array com `N` elementos e tamanho fixo | Não |
| `Vec<T>` | Vetor dono de um buffer que pode crescer | Sim, com acesso mutável |
| `&[T]` | Fatia compartilhada, com endereço do início e comprimento | Não |
| `&mut [T]` | Fatia exclusiva, permite alterar seus elementos | Não |
| `&mut Vec<T>` | Empréstimo exclusivo do vetor inteiro | Sim |
| `String` | Texto UTF-8 que possui seu armazenamento | Sim, com acesso mutável |
| `&str` | Fatia de texto UTF-8, com endereço e comprimento em bytes | Não |

`[T]` e `str` têm tamanho dinâmico. Por isso, você normalmente os usa atrás de referências como `&[T]` e `&str`, que levam a informação de comprimento. Uma fatia pode corresponder a todos os elementos ou a um intervalo.

```text
Buffer de v:           [10][20][30][40]
                        ▲   ▲
v.as_slice(), len 4 ────┘   │
&v[1..3],     len 2 ────────┘
```

As duas fatias podem coexistir porque ambas dão acesso compartilhado. O intervalo `1..3` inclui o índice 1 e termina antes do índice 3. Assim, a segunda fatia começa no `20` e contém `20` e `30`.

```rust
fn primeiro(valores: &[i32]) -> Option<&i32> {
    valores.first()
}

let array = [1, 2, 3];
let vetor = vec![4, 5, 6];
assert_eq!(primeiro(&array), Some(&1));
assert_eq!(primeiro(&vetor), Some(&4));
assert_eq!(primeiro(&vetor[1..]), Some(&5));
assert_eq!(primeiro(&[]), None);
```

`&vetor` começa como `&Vec<i32>`. No argumento da função, pode ser convertido implicitamente em `&[i32]` por coerção. O array também pode ser convertido em fatia nesse contexto. `vetor.as_slice()` torna o acesso explícito. Para criar um vetor próprio a partir de uma fatia, `fatia.to_vec()` clona seus elementos.

Em C, uma função que recebe `const int *` geralmente precisa de um parâmetro `size_t len` à parte. Em Python, `lista[1:3]` cria outra lista com referências aos mesmos objetos selecionados. Em Rust, `&vetor[1..3]` cria uma visão emprestada do intervalo. Os elementos continuam no mesmo buffer. [Slices no Rust Book](https://doc.rust-lang.org/book/ch04-03-slices.html)

### Texto é uma sequência de bytes UTF-8

```rust
let texto = String::from("olá");
let emprestado: &str = &texto;
assert_eq!(emprestado.len(), 4);
assert_eq!(emprestado.chars().count(), 3);
assert_eq!(emprestado.get(2..4), Some("á"));
assert_eq!(emprestado.get(0..3), None);
```

`á` ocupa dois bytes. O índice 3 cai dentro dele, então `get(0..3)` devolve `None`. Indexar diretamente com um intervalo inválido causaria pânico. `char` em Rust é um valor escalar Unicode. Um símbolo percebido como um único caractere pode conter mais de um `char`. Para andar com posições válidas em bytes, use `char_indices()`.

`s.trim()` devolve um `&str` que aponta para dentro de `s`. `s.to_lowercase()` produz um `String` para acomodar inclusive transformações Unicode que mudam o tamanho. Quando uma função recebe `&mut String`, ela pode substituir a string observada pelo chamador. A assinatura, por si só, não promete reaproveitar o mesmo buffer. [Strings no Rust Book](https://doc.rust-lang.org/book/ch08-02-strings.html)

## 6. Entendendo o for e a função sum

Com `values: &[i32]`, o iterador entrega referências do tipo `&i32`. Há três maneiras comuns de escrever o loop. Todas percorrem os mesmos elementos e copiam um inteiro por volta.

```rust
let values: &[i32] = &[10, 20];

for referencia in values {
    let numero: i32 = *referencia;
    assert!(numero > 0);
}

for &numero in values {
    let _: i32 = numero;
}

for numero in values.iter().copied() {
    let _: i32 = numero;
}
```

O `&` de `for &numero in values` está no **padrão** depois de `for`. Já o `&` de `for numero in &vetor` está na **expressão** depois de `in`, onde cria uma referência. Leia as duas posições separadamente.

| Expressão do loop | Tipo entregue a cada volta, com `v: Vec<T>` | Efeito para o dono |
| --- | --- | --- |
| `for x in v` | `T` | Move o vetor para o iterador |
| `for x in &v` ou `for x in v.iter()` | `&T` | Empresta os elementos para leitura |
| `for x in &mut v` ou `for x in v.iter_mut()` | `&mut T` | Empresta os elementos com acesso exclusivo |
| `for x in v.iter().copied()` | `T`, quando `T: Copy` | Copia os elementos à medida que itera |

```rust
let mut v = vec![1, 2, 3];
for x in &mut v {
    *x *= 2;
}
assert_eq!(v, [2, 4, 6]);

let nomes = vec![String::from("Alice")];
for nome in &nomes {
    assert_eq!(nome.as_str(), "Alice");
}
assert_eq!(nomes.len(), 1);
```

Em Python, o `for` sobre uma lista liga o nome da volta a cada objeto. Se você fizer `x = x * 2` para um inteiro, muda a ligação local do nome. Em Rust, `*x *= 2` quando `x: &mut i32` escreve diretamente na posição do vetor.

### O que acontece dentro de sum

No [exercício de empréstimos](module01/ex01/src/lib.rs) a assinatura é `sum(values: &[i32]) -> i64`. O chamador mantém a posse da sequência e a função calcula um inteiro de saída. Para que a soma de vários `i32` possa passar dos limites de `i32`, converta **cada número antes de somar** com `i64::from(numero)`. Todo `i32` cabe em `i64`. `[i64]::from(values)` tentaria converter a fatia inteira. Usar `<[i64]>::from(values)` ajusta a sintaxe do caminho, mas esse `From` para a fatia inteira continua inexistente.

```rust
let pequeno: i32 = 42;
let largo: i64 = i64::from(pequeno);
assert_eq!(largo, 42);

assert_eq!(u8::try_from(42i32), Ok(42));
assert!(u8::try_from(300i32).is_err());
assert_eq!(300i32 as u8, 44);
```

`From` serve quando existe uma conversão infalível adequada. `TryFrom` devolve `Ok(valor)` ou `Err(erro)`. Para inteiros, `as` pode truncar bits e mudar o valor. Isso é uma escolha diferente de verificar se o número cabe.

`checked_add` recebe os operandos, calcula e devolve um `Option`. Ele não escreve no acumulador. O `None` vem de **a soma sair do intervalo do tipo**, inclusive abaixo do mínimo. O fim do `for` é outra coisa, decidido pelo iterador.

```rust
assert_eq!(200u8.checked_add(50), Some(250));
assert_eq!(200u8.checked_add(60), None);
assert_eq!(i8::MIN.checked_add(-1), None);

let mut total = 0i64;
total = total.checked_add(42).expect("a soma deve caber em i64");
assert_eq!(total, 42);
```

`expect` extrai o valor de `Some` e dispara um pânico com a mensagem fornecida se receber `None`. Ele também funciona em `Result`, extraindo `Ok` ou entrando em pânico com `Err`. Um `try/except` em Python executaria um tratamento quando uma exceção fosse capturada. Em Rust, `match` permite escolher um tratamento, e `?` pode propagar a ausência ou o erro para o chamador.

```rust
fn soma_verificada(values: &[i32]) -> Option<i64> {
    let mut total = 0i64;
    for &numero in values {
        total = total.checked_add(i64::from(numero))?;
    }
    Some(total)
}

assert_eq!(soma_verificada(&[]), Some(0));
assert_eq!(soma_verificada(&[i32::MAX, i32::MAX]), Some(4_294_967_294));
```

Essa versão usa outra assinatura para ensinar `Option` e `?`. Quando `checked_add` devolve `None`, `?` sai da função com `None`. Um acumulador `i64` comporta os casos do exercício, incluindo dois `i32::MAX`. Em tese, um prefixo de uma fatia muito grande pode extrapolar `i64` mesmo se valores posteriores trouxerem a soma de volta ao intervalo. Quando você precisa verificar **o resultado final**, pode acumular em um tipo ainda mais largo e converter uma vez no final. Se o resultado exato estiver fora de `i64`, ele é impossível de representar na assinatura original. [checked_add na documentação padrão](https://doc.rust-lang.org/std/primitive.i64.html#method.checked_add)

| Operação | Comportamento quando a soma sai da faixa |
| --- | --- |
| `checked_add` | Devolve `None` |
| `saturating_add` | Para no limite mais próximo |
| `wrapping_add` | Dá a volta no intervalo do tipo |
| `overflowing_add` | Devolve o resultado com volta e um sinalizador de overflow |
| `+` | Entra em pânico com verificações de overflow habilitadas e dá a volta com elas desabilitadas. Por padrão, os perfis `dev` e `release` do Cargo diferem nesse ponto |

O `int` padrão de Python cresce conforme necessário, limitado pelos recursos disponíveis. Em C, overflow de soma de inteiros com sinal tem comportamento indefinido. A soma de inteiros sem sinal usa aritmética modular quando a operação é efetivamente feita no tipo sem sinal, considerando as promoções inteiras de C. [Overflow na referência de Rust](https://doc.rust-lang.org/reference/expressions/operator-expr.html#overflow)

## 7. Lifetimes

Uma **lifetime** descreve por quanto tempo uma referência pode ser usada. A anotação `'a` conecta referências em uma assinatura para que o compilador possa conferir essa validade. Ela não estende o tempo de vida dos dados.

### Referência para um valor que já foi destruído

```compile_fail,E0597
let referencia;
{
    let texto = String::from("CHAT");
    referencia = texto.as_str();
}
println!("{referencia}");
```

O `String` é destruído no bloco interno. Após o bloco, o empréstimo ainda seria usado pelo `println!`. Em C, um erro parecido ocorre quando se guarda um ponteiro para uma variável local e se usa o ponteiro depois que a função retorna. Python gerencia a duração de objetos por meio das referências que os mantêm alcançáveis.

Se a função cria o texto e precisa entregá-lo ao chamador, pode retornar o `String` dono.

```rust
fn criar_comando() -> String {
    String::from("CHAT GLOBAL oi")
}
let comando = criar_comando();
assert!(comando.starts_with("CHAT"));
```

Um valor temporário também pode acabar cedo demais. Aqui, `.as_str()` empresta de um `String` que termina na própria instrução do `let`.

```compile_fail,E0716
let parte = String::from("CHAT").as_str();
println!("{parte}");
```

Dar um nome ao dono, com `let texto = String::from("CHAT");` seguido de `let parte = texto.as_str();`, mantém o `String` válido até o fim do escopo de `texto`, se ele não for movido ou substituído antes. [Duração de temporários](https://doc.rust-lang.org/reference/destructors.html#temporary-scopes)

### Referência devolvida a partir da entrada

```rust
fn primeira_palavra(texto: &str) -> &str {
    texto.split_whitespace().next().unwrap_or("")
}

let linha = String::from("  CHAT GLOBAL oi");
let verbo = primeira_palavra(&linha);
assert_eq!(verbo, "CHAT");
```

A assinatura pode ser lida como `fn primeira_palavra<'a>(texto: &'a str) -> &'a str`. Com uma única lifetime de entrada, a saída emprestada recebe essa lifetime pelas regras de inferência da assinatura, chamadas **elision**. Em métodos com `&self` ou `&mut self`, a regra de elision para o receptor liga as lifetimes omitidas da saída ao empréstimo de `self`.

Agora considere duas entradas:

```rust
fn maior<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() { a } else { b }
}

let a = String::from("CHAT");
let escolhido;
{
    let b = String::from("LOOK");
    escolhido = maior(&a, &b);
    assert_eq!(escolhido, "CHAT");
}
// Usar escolhido aqui exigiria que b continuasse válido.
```

A função pode devolver uma referência de qualquer entrada. Para cada chamada, `'a` é um período que ambas conseguem cobrir. As duas variáveis podem ter durações diferentes. A referência retornada fica limitada ao período em comum. [Lifetimes no Rust Book](https://doc.rust-lang.org/book/ch10-03-lifetime-syntax.html)

### Uma struct que empresta dados

A mesma ideia entra no [exercício do tokenizer](module01/subject.md#ex03--lifetimes). Um leitor guarda uma fatia recebida de fora, e seu método pode devolver uma fatia do texto de entrada.

```rust
struct Leitor<'a> {
    resto: &'a str,
}

impl<'a> Leitor<'a> {
    fn proxima_palavra(&mut self) -> Option<&'a str> {
        let texto = self.resto.trim_start();
        if texto.is_empty() {
            return None;
        }
        let fim = texto.find(char::is_whitespace).unwrap_or(texto.len());
        let (palavra, resto) = texto.split_at(fim);
        self.resto = resto;
        Some(palavra)
    }
}

let linha = String::from("CHAT GLOBAL oi");
let primeiro;
{
    let mut leitor = Leitor { resto: &linha };
    primeiro = leitor.proxima_palavra();
    assert_eq!(leitor.proxima_palavra(), Some("GLOBAL"));
}
assert_eq!(primeiro, Some("CHAT"));
```

`&mut self` é o empréstimo curto que permite atualizar o cursor. A saída `&'a str` aponta para a entrada, então pode continuar válida depois de destruir o leitor. Com `Option<&str>` e a elision do método, a saída ficaria ligada a `&mut self`, e guardar a primeira palavra para usá-la depois poderia impedir uma segunda chamada mutável nesse intervalo.

### Dois sentidos de static

- `&'static str` é uma referência que pode permanecer válida durante toda a execução. Literais como `"CHAT"` se encaixam.
- `T: 'static` é uma restrição sobre um tipo. Um `String` dono dos próprios bytes satisfaz essa restrição. Você pode criar e destruir uma variável desse tipo em um único bloco. Um tipo com uma referência emprestada de curta duração não satisfaz essa restrição.

## 8. Escolhendo a assinatura

| A função precisa fazer | Parâmetro que expressa isso | Exemplo no módulo |
| --- | --- | --- |
| Assumir a posse do vetor | `Vec<T>` | `push_owned` |
| Ler uma sequência de elementos | `&[T]` | `sum` |
| Alterar posições existentes | `&mut [T]` | `swap_ends` |
| Alterar a quantidade de elementos | `&mut Vec<T>` | `push_twice` |
| Ler ou devolver uma parte do texto | `&str` | `first_word` |
| Atualizar o texto que pertence ao chamador | `&mut String` | `normalize_name` |
| Receber um texto e reaproveitar sua alocação no retorno | `String` | Primeiro parâmetro de `join_owned` |

Pense no que a função realmente usa. Se só precisa somar, uma fatia aceita vetores, arrays e subintervalos. Se precisa inserir, o acesso ao `Vec` inteiro permite ajustar comprimento e capacidade. Para devolver parte de um valor recebido, uma fatia pode evitar alocação. Para devolver dados recém-criados que precisam sobreviver à chamada, retorne um valor dono como `String` ou `Vec<T>`. [Enunciado do módulo 01](module01/subject.md)

Quando se usa um método como `v.push(x)`, o compilador empresta `v` de acordo com o receptor `&mut self`. Um `&mut T` pode ser **reemprestado** por um período mais curto. Isso permite passá-lo a uma função que o modifica e depois continuar usando o acesso original.

```rust
fn aumentar(x: &mut i32) {
    *x += 1;
}

let mut numero = 0;
let acesso = &mut numero;
aumentar(acesso); // a chamada usa um reempréstimo
aumentar(acesso);
assert_eq!(*acesso, 2);
```

## 9. Compartilhar ownership e mutar por dentro

No módulo 01, `Vec`, `String` e empréstimos simples cobrem os exercícios. Os tipos abaixo implementam modelos adicionais, que aparecem à medida que o programa ganha estruturas compartilhadas e threads.

| Tipo | Papel |
| --- | --- |
| `Box<T>` | Um dono para um valor alocado na heap, como um nó de árvore com filhos recursivos |
| `Rc<T>` | Vários donos no mesmo thread, com contagem de referências fortes |
| `Arc<T>` | Contagem de donos com operações atômicas, útil para vários threads quando o tipo interno dá suporte |
| `Weak<T>` | Referência contada sem posse forte. `upgrade()` devolve um dono forte em `Some` enquanto o valor estiver vivo |
| `Cell<T>` | Mutabilidade interior com operações como substituir um valor ou copiar valores `Copy` |
| `RefCell<T>` | Empréstimos verificados em execução. Um conflito em `borrow_mut()` causa pânico, e `try_borrow_mut()` devolve um erro |
| `Mutex<T>` | Acesso exclusivo sincronizado. A guarda mantém o bloqueio até ser destruída |

`Box` controla onde o valor é armazenado e quem o possui. `Rc` e `Arc` resolvem quem mantém o valor vivo. `RefCell` e `Mutex` controlam como esse valor pode ser acessado. Por isso, você pode encontrar combinações como `Rc<RefCell<T>>` em um thread ou `Arc<Mutex<T>>` entre threads.

```rust
use std::rc::Rc;

let a = Rc::new(String::from("Alice"));
let b = Rc::clone(&a);
assert_eq!(Rc::strong_count(&b), 2);
drop(a);
assert_eq!(b.as_str(), "Alice");
```

A analogia com Python fica mais próxima aqui, porque `b` é outro dono forte e mantém o objeto vivo. Um ciclo só de referências fortes pode manter valores vivos indefinidamente. `Weak` pode representar uma ligação de volta em que a outra ponta fica livre para ser destruída.

`Arc` sincroniza a contagem de referências fortes. Para alterar dados compartilhados entre threads, você pode usar um `Mutex` por dentro. Em termos gerais, `Send` permite transferir um valor entre threads e `Sync` permite compartilhar referências a ele entre threads. [Ponteiros inteligentes](https://doc.rust-lang.org/book/ch15-00-smart-pointers.html), [Estado compartilhado entre threads](https://doc.rust-lang.org/book/ch16-03-shared-state.html)

## 10. Diagnóstico, experimentos e leitura

### Quando o compilador reclama

| Mensagem | O que procurar no código |
| --- | --- |
| `used binding ... isn't initialized` / E0381 | Existe um caminho até o uso que pula a inicialização? |
| `borrow of moved value` / E0382 | Uma atribuição, função por valor ou `for x in v` pegou a posse? |
| `cannot borrow ... as mutable` / E0596 | O binding precisa de `mut`? O parâmetro foi declarado com `&` onde o código precisa de `&mut`? |
| `cannot borrow ... as mutable because it is also borrowed as immutable` / E0502 | Há um uso futuro da referência compartilhada que mantém o empréstimo ativo? |
| `cannot borrow ... as mutable more than once at a time` / E0499 | É possível encerrar um empréstimo primeiro ou separar as regiões com `split_at_mut`? |
| `does not live long enough` / E0597 | O valor referenciado sai de escopo antes do último uso da referência? |
| `cannot return value referencing local variable` / E0515 | A saída pode carregar o valor dono ou emprestar da entrada? |
| `temporary value dropped while borrowed` / E0716 | O resultado intermediário que você emprestou precisa de um nome próprio? |
| `expected i64, found Option<i64>` / E0308 | Qual deve ser o comportamento quando a operação devolve `None`? |

Quando estiver em dúvida, escreva o tipo da variável e siga o primeiro erro até a assinatura da operação. Para ver uma explicação do compilador para um código específico, use, por exemplo, `rustc --explain E0502`.

### Experimentos rápidos

1. **Vetor vazio.** Imprima `len()` e `capacity()` antes e depois do primeiro `push`. Crie depois outro vetor com `with_capacity(8)` e compare.
2. **Move e empréstimo.** Comece com `let a = vec![10, 20]; let b = a;` e tente usar os dois. Troque pela atribuição `let b = &a;` e observe de quem é a posse.
3. **Empréstimo e realocação.** Guarde `let x = &v[0];` e tente usar `x` depois de `v.push(30)`. Mova a leitura para antes do `push`. Depois, experimente `let x = v[0];` para comparar o comportamento com o inteiro copiado.
4. **Iteração.** Tente `for &s in &nomes` com `Vec<String>`. O padrão tentaria mover cada `String` para fora de uma referência compartilhada. Troque por `for s in &nomes` e observe que `s` tem tipo `&String`.
5. **Lifetime.** Crie uma fatia com `trim()` dentro de um bloco e tente usá-la fora. Compare uma string dona criada dentro do bloco com uma string dona criada fora dele.
6. **Overflow.** Faça uma soma com `u8` para observar quando `checked_add` devolve `None`. Troque o acumulador por `u16`, convertendo cada valor antes de somar.

Os exemplos Rust válidos podem ser compilados em conjunto com os que demonstram erros esperados:

```sh
rustdoc --edition 2021 --test MEMORIA_E_OWNERSHIP.md
```

Para continuar no repositório, o módulo 01 leva dos movimentos em `ex00` às fatias e lifetimes em `ex02` e `ex03`. O módulo 04 usa posse compartilhada entre threads. [Módulo 01](module01/subject.md), [Módulo 04](module04/subject.md)
