# Rust 宏 API 学习指南

## 概述

Rust 的宏系统分为两大类：
1. **声明宏（Declarative Macros）** - 使用 `macro_rules!` 语法
2. **过程宏（Procedural Macros）** - 使用 `proc_macro` API

本文档主要介绍过程宏的 API，因为它们在代码生成和编译时代码操作中更强大。

## 过程宏类型

### 1. 函数式宏（Function-like Macros）
```rust
#[proc_macro]
pub fn my_macro(input: TokenStream) -> TokenStream {
    // 宏实现
}
```

### 2. 派生宏（Derive Macros）
```rust
#[proc_macro_derive(MyTrait)]
pub fn derive_my_trait(input: TokenStream) -> TokenStream {
    // 宏实现
}
```

### 3. 属性宏（Attribute Macros）
```rust
#[proc_macro_attribute]
pub fn my_attribute(attr: TokenStream, item: TokenStream) -> TokenStream {
    // 宏实现
}
```

## 核心 API 类型

### TokenStream
- **作用**: 表示代码的 token 流，是宏的输入和输出
- **特点**: 不可变的，可以克隆和扩展

```rust
use proc_macro::TokenStream;

// 创建空的 TokenStream
let empty = TokenStream::new();

// 从字符串创建
let tokens: TokenStream = "let x = 42;".parse().unwrap();
```

### TokenTree
表示单个 token 的枚举：

```rust
use proc_macro::{TokenTree, Literal, Ident, Punct, Group};

enum TokenTree {
    Literal(Literal),    // 字面量：字符串、数字、字符等
    Ident(Ident),        // 标识符：变量名、函数名等
    Punct(Punct),        // 标点符号：+, -, ,, ; 等
    Group(Group),        // 分组：( ), [ ], { } 包围的内容
}
```

#### Literal（字面量）
```rust
use proc_macro::Literal;

// 创建不同类型的字面量
let string_lit = Literal::string("hello");
let int_lit = Literal::i32_unsuffixed(42);
let float_lit = Literal::f64_unsuffixed(3.14);
```

#### Ident（标识符）
```rust
use proc_macro::Ident;

// 创建标识符
let var_name = Ident::new("my_variable", Span::call_site());
```

#### Punct（标点符号）
```rust
use proc_macro::{Punct, Spacing};

// 创建标点符号
let plus = Punct::new('+', Spacing::Alone);  // 前后有空格
let arrow = Punct::new('-', Spacing::Joint); // 与下一个 token 相邻
let arrow2 = Punct::new('>', Spacing::Alone);
```

#### Group（分组）
```rust
use proc_macro::{Group, Delimiter};

// 创建分组
let paren_group = Group::new(Delimiter::Parenthesis, tokens);
let brace_group = Group::new(Delimiter::Brace, tokens);
let bracket_group = Group::new(Delimiter::Bracket, tokens);
```

### Delimiter（分隔符）
```rust
enum Delimiter {
    Parenthesis,  // ( )
    Brace,        // { }
    Bracket,      // [ ]
    None,         // 无分隔符
}
```

### Spacing（间距）
```rust
enum Spacing {
    Alone,  // 标点符号前后有空格
    Joint,  // 标点符号与下一个 token 相邻
}
```

## 常用 API 函数

### TokenStream 操作
```rust
// 扩展 TokenStream
let mut stream = TokenStream::new();
stream.extend(another_stream);

// 从 TokenTree 创建
let tree = TokenTree::Ident(ident);
let stream = TokenStream::from(tree);

// 从多个 TokenTree 创建
let stream = TokenStream::from_iter(vec![tree1, tree2, tree3]);
```

### 错误处理
```rust
// 编译时错误
compile_error!("这是一个编译错误");

// 带位置的错误
compile_error!(span => "在特定位置的错误");
```

## 实际应用示例

### 1. 简单的代码生成宏
```rust
#[proc_macro]
pub fn generate_struct(input: TokenStream) -> TokenStream {
    let struct_name = "GeneratedStruct";
    let field_name = "value";
    
    let output = format!(
        "struct {} {{ {}: i32 }}",
        struct_name, field_name
    );
    
    output.parse().unwrap()
}
```

### 2. 派生宏示例
```rust
#[proc_macro_derive(MyDebug)]
pub fn derive_my_debug(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = input.ident;
    
    let output = quote! {
        impl std::fmt::Debug for #name {
            fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                write!(f, "{}", stringify!(#name))
            }
        }
    };
    
    TokenStream::from(output)
}
```

### 3. 属性宏示例
```rust
#[proc_macro_attribute]
pub fn my_attribute(attr: TokenStream, item: TokenStream) -> TokenStream {
    // attr: 宏的参数
    // item: 被标记的项
    
    // 处理逻辑...
    item // 返回修改后的项
}
```

## 辅助库

### syn
用于解析 Rust 代码：
```rust
use syn::{parse_macro_input, DeriveInput, ItemStruct};

// 解析为 DeriveInput（用于派生宏）
let input = parse_macro_input!(input as DeriveInput);

// 解析为 ItemStruct
let input = parse_macro_input!(input as ItemStruct);
```

### quote
用于生成 Rust 代码：
```rust
use quote::quote;

let name = syn::Ident::new("MyStruct", proc_macro2::Span::call_site());
let output = quote! {
    struct #name {
        field: i32,
    }
};
```

### proc_macro2
提供更友好的 API：
```rust
use proc_macro2::{TokenStream, Ident, Span};

// 创建标识符
let ident = Ident::new("my_var", Span::call_site());

// 创建 TokenStream
let tokens: TokenStream = "let x = 42;".parse().unwrap();
```

## 最佳实践

### 1. 错误处理
```rust
// 总是提供有意义的错误信息
if !is_valid_input(&input) {
    return TokenStream::from(quote! {
        compile_error!("输入格式无效");
    });
}
```

### 2. 性能考虑
```rust
// 避免在宏中进行复杂的计算
// 宏应该专注于代码生成，而不是业务逻辑
```

### 3. 文档和测试
```rust
// 为宏提供清晰的文档
/// 这是一个示例宏
/// 
/// # 用法
/// ```
/// my_macro!(some_input);
/// ```
#[proc_macro]
pub fn my_macro(input: TokenStream) -> TokenStream {
    // 实现
}
```

## 调试技巧

### 1. 打印 TokenStream
```rust
#[proc_macro]
pub fn debug_macro(input: TokenStream) -> TokenStream {
    println!("Input: {:?}", input);
    input
}
```

### 2. 使用 cargo-expand
```bash
cargo install cargo-expand
cargo expand
```

## 常见陷阱

1. **TokenStream 不可变**: 需要克隆或创建新的
2. **Span 信息**: 保持正确的源代码位置信息
3. **错误处理**: 总是提供有意义的编译错误
4. **性能**: 避免在宏中进行复杂计算

## 总结

Rust 的宏 API 提供了强大的编译时代码操作能力。通过理解 `TokenStream`、`TokenTree` 等核心类型，以及 `syn`、`quote` 等辅助库，可以创建高效、类型安全的代码生成工具。

记住：宏应该专注于代码生成，保持简单和可维护性。
