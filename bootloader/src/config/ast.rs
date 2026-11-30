use alloc::vec::Vec;

use super::{
    object::{Object, ObjectRef},
    token::TokenKind,
};

pub type ID = usize;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExprId(ID);

#[derive(Debug)]
pub struct AST(Vec<Expr>);

impl AST {
    #[inline]
    pub fn get(&self, id: ExprId) -> &Expr {
        if id.0 == ID::MAX {
            &Expr::NullExpr
        } else {
            unsafe { self.0.get_unchecked(id.0) }
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub enum Expr {
    Identifier {},

    UnaryOp {
        op: TokenKind,
        expr: ExprId,
    },

    BinaryOp {
        op: TokenKind,
        lhs: ExprId,
        rhs: ExprId,
    },

    Call {
        func: ExprId,
    },

    If {
        cond: ExprId,
        then_blk: ExprId,
        else_blk: ExprId,
    },

    Block {
        expr: ExprId,
    },

    #[allow(clippy::enum_variant_names)]
    ExprRef {
        expr: ExprId,
        next: ExprId,
    },

    #[allow(clippy::enum_variant_names)]
    NullExpr,
}

impl Expr {
    pub fn eval(self, ast: &AST) -> ObjectRef {
        match self {
            Expr::Identifier {} => ObjectRef::new(Object::Null),

            Expr::UnaryOp { op, expr } => match op {
                TokenKind::OpSub => ast.get(expr).eval(ast).negate(),
                TokenKind::OpNot => ast.get(expr).eval(ast).not(),
                TokenKind::OpBwNot => ast.get(expr).eval(ast).bw_not(),
                _ => core::unreachable!("invalid unary operation"),
            },
            Expr::BinaryOp { op, lhs, rhs } => match op {
                TokenKind::OpAdd => ast.get(lhs).eval(ast).add(ast.get(rhs).eval(ast)),
                TokenKind::OpSub => ast.get(lhs).eval(ast).subtract(ast.get(rhs).eval(ast)),
                _ => core::unreachable!("invalid binary operation"),
            },

            Expr::If {
                cond,
                then_blk,
                else_blk,
            } => match ast.get(cond).eval(ast).as_ref() {
                Object::Boolean(false) | Object::Null => ast.get(else_blk).eval(ast),
                _ => ast.get(then_blk).eval(ast),
            },

            Expr::Call { func } => {
                let callable = ast.get(func).eval(ast);
                callable.call()
            }

            Expr::Block { expr } => ast.get(expr).eval(ast),

            Expr::ExprRef { expr, next } => {
                if next.0 != ID::MAX {
                    ast.get(expr).eval(ast);
                    ast.get(next).eval(ast)
                } else {
                    ast.get(expr).eval(ast)
                }
            }

            Expr::NullExpr => ObjectRef::new(Object::Null),
        }
    }
}
