//! The parsed form of an XPath 1.0 expression.

#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    Binary(BinOp, Box<Expr>, Box<Expr>),
    Negate(Box<Expr>),
    Union(Box<Expr>, Box<Expr>),
    Literal(String),
    Number(f64),
    Call(String, Vec<Expr>),
    /// `$name`: a flow variable, read when the expression is evaluated.
    Variable(String),
    Path(Path),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinOp {
    Or,
    And,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    Add,
    Sub,
    Mul,
    Div,
    Mod,
}

/// A location path, or a filter expression followed by steps.
#[derive(Debug, Clone, PartialEq)]
pub struct Path {
    pub start: Start,
    pub steps: Vec<Step>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Start {
    /// `/...`: the document.
    Root,
    /// A relative path: the context node.
    Context,
    /// `(expr)[predicate]...`: the nodes an expression selects.
    Filter(Box<Expr>, Vec<Expr>),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Step {
    pub axis: Axis,
    pub test: NodeTest,
    pub predicates: Vec<Expr>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Axis {
    Child,
    Descendant,
    DescendantOrSelf,
    SelfNode,
    Attribute,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NodeTest {
    /// A name with its namespace URI resolved; `None` is no namespace.
    Name(Option<String>, String),
    /// `prefix:*`: any name in the namespace.
    Namespace(String),
    /// `*`: any element (or any attribute on the attribute axis).
    AnyName,
    Text,
    Comment,
    ProcessingInstruction,
    /// `node()`.
    AnyNode,
}
