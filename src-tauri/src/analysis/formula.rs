use crate::analysis::map_ops::{
    MapOpResult, MapOperand, OpType, filter_coords, hull_of_finite, intersect_hulls, linspace,
};
use crate::analysis::section::{grid_interpolator, query_grid};
use crate::core::error::{AppError, AppResult};
use crate::core::model::Grid;
use scirs2_interpolate::interpnd::RegularGridInterpolator;
use serde::Deserialize;

const MAX_EXPR_CHARS: usize = 4096;
const MAX_TOKENS: usize = 1024;
const MAX_PARSE_DEPTH: usize = 64;
const QUERY_BATCH: usize = 262_144;

fn default_scale() -> f64 {
    1.0
}

fn default_op_type() -> OpType {
    OpType::ByM1Coords
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FormulaCombineRequest {
    pub m1: MapOperand,
    pub m2: MapOperand,
    pub formula: String,
    /// M2 查询坐标倍率：x_aux = m2_x_scale * x，y_aux = m2_y_scale * y。
    #[serde(default = "default_scale")]
    pub m2_x_scale: f64,
    #[serde(default = "default_scale")]
    pub m2_y_scale: f64,
    #[serde(default = "default_op_type")]
    pub op_type: OpType,
}

#[derive(Debug, Clone, PartialEq)]
enum Token {
    Num(f64),
    Ident(String),
    Plus,
    Minus,
    Star,
    Slash,
    Caret,
    LParen,
    RParen,
    Comma,
}

impl Token {
    fn describe(&self) -> String {
        match self {
            Token::Num(v) => format!("数值 {v}"),
            Token::Ident(name) => format!("标识符 \"{name}\""),
            Token::Plus => "'+'".into(),
            Token::Minus => "'-'".into(),
            Token::Star => "'*'".into(),
            Token::Slash => "'/'".into(),
            Token::Caret => "'^'".into(),
            Token::LParen => "'('".into(),
            Token::RParen => "')'".into(),
            Token::Comma => "','".into(),
        }
    }
}

fn tokenize(input: &str) -> AppResult<Vec<Token>> {
    if input.trim().is_empty() {
        return Err(AppError::new("请输入自定义公式，例如 M1 / (0.92 * M2)"));
    }
    if input.chars().count() > MAX_EXPR_CHARS {
        return Err(AppError::new("公式长度超出限制（最多 4096 个字符）"));
    }
    let bytes = input.as_bytes();
    let mut i = 0;
    let mut tokens = Vec::new();
    while i < bytes.len() {
        let b = bytes[i];
        if b.is_ascii_whitespace() {
            i += 1;
            continue;
        }
        let token = match b {
            b'+' => {
                i += 1;
                Token::Plus
            }
            b'-' => {
                i += 1;
                Token::Minus
            }
            b'*' => {
                i += 1;
                Token::Star
            }
            b'/' => {
                i += 1;
                Token::Slash
            }
            b'^' => {
                i += 1;
                Token::Caret
            }
            b'(' => {
                i += 1;
                Token::LParen
            }
            b')' => {
                i += 1;
                Token::RParen
            }
            b',' => {
                i += 1;
                Token::Comma
            }
            b'0'..=b'9' | b'.' => {
                let start = i;
                let mut saw_digit = false;
                while i < bytes.len() && bytes[i].is_ascii_digit() {
                    i += 1;
                    saw_digit = true;
                }
                if i < bytes.len() && bytes[i] == b'.' {
                    i += 1;
                    while i < bytes.len() && bytes[i].is_ascii_digit() {
                        i += 1;
                        saw_digit = true;
                    }
                }
                if !saw_digit {
                    let ch = input[i..].chars().next().unwrap_or('?');
                    return Err(AppError::new(format!("无法识别的字符 \"{ch}\"（位置 {}）", i + 1)));
                }
                if i < bytes.len() && (bytes[i] == b'e' || bytes[i] == b'E') {
                    i += 1;
                    if i < bytes.len() && (bytes[i] == b'+' || bytes[i] == b'-') {
                        i += 1;
                    }
                    let digits_start = i;
                    while i < bytes.len() && bytes[i].is_ascii_digit() {
                        i += 1;
                    }
                    if i == digits_start {
                        return Err(AppError::new("数值科学计数法不完整（如 1e-3 缺少有效指数）"));
                    }
                }
                let text = &input[start..i];
                let value: f64 = text
                    .parse()
                    .map_err(|_| AppError::new(format!("无法解析数值 \"{text}\"")))?;
                if !value.is_finite() {
                    return Err(AppError::new(format!("常量 {text} 不是有限浮点数")));
                }
                Token::Num(value)
            }
            b'_' | b'a'..=b'z' | b'A'..=b'Z' => {
                let start = i;
                i += 1;
                while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                    i += 1;
                }
                Token::Ident(input[start..i].to_string())
            }
            _ => {
                let ch = input[i..].chars().next().unwrap_or('?');
                return Err(AppError::new(format!(
                    "公式包含不支持的字符 \"{ch}\"；只允许数字、M1/M2、运算符 + - * / ^、括号、逗号及 sqrt/abs/min/max/pow 函数"
                )));
            }
        };
        tokens.push(token);
        if tokens.len() > MAX_TOKENS {
            return Err(AppError::new("公式过于复杂（运算符或项数过多）"));
        }
    }
    Ok(tokens)
}

#[derive(Debug, Clone)]
enum Expr {
    Const(f64),
    M1,
    M2,
    Neg(Box<Expr>),
    Add(Box<Expr>, Box<Expr>),
    Sub(Box<Expr>, Box<Expr>),
    Mul(Box<Expr>, Box<Expr>),
    Div(Box<Expr>, Box<Expr>),
    Pow(Box<Expr>, Box<Expr>),
    Abs(Box<Expr>),
    Sqrt(Box<Expr>),
    Min(Box<Expr>, Box<Expr>),
    Max(Box<Expr>, Box<Expr>),
}

struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.pos)
    }

    fn advance(&mut self) {
        self.pos += 1;
    }

    fn expect(&mut self, expected: Token, label: &str) -> AppResult<()> {
        if self.peek() == Some(&expected) {
            self.advance();
            Ok(())
        } else {
            let found = self
                .peek()
                .map(Token::describe)
                .unwrap_or_else(|| "公式结尾".into());
            Err(AppError::new(format!("{label}，实际遇到 {found}")))
        }
    }

    fn parse_expr(&mut self, depth: usize) -> AppResult<Expr> {
        if depth > MAX_PARSE_DEPTH {
            return Err(AppError::new("公式括号/运算嵌套过深（最多 64 层）"));
        }
        let mut left = self.parse_term(depth + 1)?;
        loop {
            match self.peek() {
                Some(Token::Plus) => {
                    self.advance();
                    let right = self.parse_term(depth + 1)?;
                    left = Expr::Add(Box::new(left), Box::new(right));
                }
                Some(Token::Minus) => {
                    self.advance();
                    let right = self.parse_term(depth + 1)?;
                    left = Expr::Sub(Box::new(left), Box::new(right));
                }
                _ => break,
            }
        }
        Ok(left)
    }

    fn parse_term(&mut self, depth: usize) -> AppResult<Expr> {
        let mut left = self.parse_unary(depth + 1)?;
        loop {
            match self.peek() {
                Some(Token::Star) => {
                    self.advance();
                    let right = self.parse_unary(depth + 1)?;
                    left = Expr::Mul(Box::new(left), Box::new(right));
                }
                Some(Token::Slash) => {
                    self.advance();
                    let right = self.parse_unary(depth + 1)?;
                    left = Expr::Div(Box::new(left), Box::new(right));
                }
                _ => break,
            }
        }
        Ok(left)
    }

    fn parse_unary(&mut self, depth: usize) -> AppResult<Expr> {
        if depth > MAX_PARSE_DEPTH {
            return Err(AppError::new("公式嵌套过深（最多 64 层）"));
        }
        match self.peek() {
            Some(Token::Plus) => {
                self.advance();
                self.parse_unary(depth + 1)
            }
            Some(Token::Minus) => {
                self.advance();
                Ok(Expr::Neg(Box::new(self.parse_unary(depth + 1)?)))
            }
            _ => self.parse_power(depth + 1),
        }
    }

    fn parse_power(&mut self, depth: usize) -> AppResult<Expr> {
        let base = self.parse_primary(depth + 1)?;
        if self.peek() == Some(&Token::Caret) {
            self.advance();
            // 右结合，并允许 2^-3 这样的负指数。
            let exponent = self.parse_unary(depth + 1)?;
            Ok(Expr::Pow(Box::new(base), Box::new(exponent)))
        } else {
            Ok(base)
        }
    }

    fn parse_primary(&mut self, depth: usize) -> AppResult<Expr> {
        let Some(token) = self.peek().cloned() else {
            return Err(AppError::new("公式不完整，结尾缺少数值、变量或括号"));
        };
        match token {
            Token::Num(value) => {
                self.advance();
                Ok(Expr::Const(value))
            }
            Token::LParen => {
                self.advance();
                let inner = self.parse_expr(depth + 1)?;
                self.expect(Token::RParen, "左括号缺少匹配的右括号 ')'")?;
                Ok(inner)
            }
            Token::Ident(name) => {
                self.advance();
                let upper = name.to_ascii_uppercase();
                if upper == "M1" {
                    return Ok(Expr::M1);
                }
                if upper == "M2" {
                    return Ok(Expr::M2);
                }
                let lower = name.to_ascii_lowercase();
                if lower == "pi" {
                    return Ok(Expr::Const(std::f64::consts::PI));
                }
                match lower.as_str() {
                    "sqrt" | "abs" | "min" | "max" | "pow" => {
                        self.expect(Token::LParen, "函数缺少左括号 '('")?;
                        let a = self.parse_expr(depth + 1)?;
                        if lower == "min" || lower == "max" || lower == "pow" {
                            self.expect(Token::Comma, "双参数函数缺少英文逗号 ','")?;
                            let b = self.parse_expr(depth + 1)?;
                            self.expect(Token::RParen, "函数缺少右括号 ')'")?;
                            match lower.as_str() {
                                "min" => Ok(Expr::Min(Box::new(a), Box::new(b))),
                                "max" => Ok(Expr::Max(Box::new(a), Box::new(b))),
                                _ => Ok(Expr::Pow(Box::new(a), Box::new(b))),
                            }
                        } else {
                            self.expect(Token::RParen, "函数缺少右括号 ')'")?;
                            if lower == "sqrt" {
                                Ok(Expr::Sqrt(Box::new(a)))
                            } else {
                                Ok(Expr::Abs(Box::new(a)))
                            }
                        }
                    }
                    _ => Err(AppError::new(format!(
                        "未知标识符或函数 \"{name}\"；支持 M1、M2、pi 与 sqrt / abs / min / max / pow"
                    ))),
                }
            }
            _ => Err(AppError::new(format!(
                "公式中出现意外内容 {}（应为数值、M1 或 M2）",
                token.describe()
            ))),
        }
    }
}

#[derive(Debug, Clone, Copy)]
enum Instr {
    Const(f64),
    LoadM1,
    LoadM2,
    Neg,
    Add,
    Sub,
    Mul,
    Div,
    Pow,
    Abs,
    Sqrt,
    Min,
    Max,
}

fn compile_expr(expr: &Expr, out: &mut Vec<Instr>) {
    match expr {
        Expr::Const(v) => out.push(Instr::Const(*v)),
        Expr::M1 => out.push(Instr::LoadM1),
        Expr::M2 => out.push(Instr::LoadM2),
        Expr::Neg(a) => {
            compile_expr(a, out);
            out.push(Instr::Neg);
        }
        Expr::Add(a, b) => {
            compile_expr(a, out);
            compile_expr(b, out);
            out.push(Instr::Add);
        }
        Expr::Sub(a, b) => {
            compile_expr(a, out);
            compile_expr(b, out);
            out.push(Instr::Sub);
        }
        Expr::Mul(a, b) => {
            compile_expr(a, out);
            compile_expr(b, out);
            out.push(Instr::Mul);
        }
        Expr::Div(a, b) => {
            compile_expr(a, out);
            compile_expr(b, out);
            out.push(Instr::Div);
        }
        Expr::Pow(a, b) => {
            compile_expr(a, out);
            compile_expr(b, out);
            out.push(Instr::Pow);
        }
        Expr::Abs(a) => {
            compile_expr(a, out);
            out.push(Instr::Abs);
        }
        Expr::Sqrt(a) => {
            compile_expr(a, out);
            out.push(Instr::Sqrt);
        }
        Expr::Min(a, b) => {
            compile_expr(a, out);
            compile_expr(b, out);
            out.push(Instr::Min);
        }
        Expr::Max(a, b) => {
            compile_expr(a, out);
            compile_expr(b, out);
            out.push(Instr::Max);
        }
    }
}

struct Program {
    code: Vec<Instr>,
    uses_m1: bool,
    uses_m2: bool,
}

fn usage_flags(expr: &Expr) -> (bool, bool) {
    match expr {
        Expr::Const(_) => (false, false),
        Expr::M1 => (true, false),
        Expr::M2 => (false, true),
        Expr::Neg(a) | Expr::Abs(a) | Expr::Sqrt(a) => usage_flags(a),
        Expr::Add(a, b)
        | Expr::Sub(a, b)
        | Expr::Mul(a, b)
        | Expr::Div(a, b)
        | Expr::Pow(a, b)
        | Expr::Min(a, b)
        | Expr::Max(a, b) => {
            let (l1, l2) = usage_flags(a);
            let (r1, r2) = usage_flags(b);
            (l1 || r1, l2 || r2)
        }
    }
}

fn parse_program(input: &str) -> AppResult<Program> {
    let tokens = tokenize(input)?;
    let mut parser = Parser { tokens, pos: 0 };
    let expr = parser.parse_expr(0)?;
    if parser.pos != parser.tokens.len() {
        let found = parser.tokens[parser.pos].describe();
        return Err(AppError::new(format!("公式末尾有多余内容：{found}（请检查运算符是否遗漏）")));
    }
    let (uses_m1, uses_m2) = usage_flags(&expr);
    let mut code = Vec::new();
    compile_expr(&expr, &mut code);
    Ok(Program { code, uses_m1, uses_m2 })
}

#[inline]
fn eval_point(program: &[Instr], m1: f64, m2: f64, stack: &mut Vec<f64>) -> f64 {
    stack.clear();
    for instr in program {
        match *instr {
            Instr::Const(v) => stack.push(v),
            Instr::LoadM1 => stack.push(m1),
            Instr::LoadM2 => stack.push(m2),
            Instr::Neg => {
                if let Some(top) = stack.last_mut() {
                    *top = -*top;
                }
            }
            Instr::Abs => {
                if let Some(top) = stack.last_mut() {
                    *top = top.abs();
                }
            }
            Instr::Sqrt => {
                if let Some(top) = stack.last_mut() {
                    *top = top.sqrt();
                }
            }
            Instr::Add | Instr::Sub | Instr::Mul | Instr::Div | Instr::Pow | Instr::Min | Instr::Max => {
                if stack.len() < 2 {
                    stack.clear();
                    return f64::NAN;
                }
                let b = stack.pop().unwrap_or(f64::NAN);
                let a = stack.pop().unwrap_or(f64::NAN);
                let value = match instr {
                    Instr::Add => a + b,
                    Instr::Sub => a - b,
                    Instr::Mul => a * b,
                    Instr::Div => a / b,
                    Instr::Pow => a.powf(b),
                    Instr::Min => {
                        if a.is_nan() || b.is_nan() {
                            f64::NAN
                        } else {
                            a.min(b)
                        }
                    }
                    Instr::Max => {
                        if a.is_nan() || b.is_nan() {
                            f64::NAN
                        } else {
                            a.max(b)
                        }
                    }
                    _ => f64::NAN,
                };
                stack.push(value);
            }
        }
    }
    if stack.len() == 1 {
        stack[0]
    } else {
        f64::NAN
    }
}

fn eval_values(program: &Program, a: &[f64], b: &[f64]) -> Vec<f64> {
    let mut stack = Vec::with_capacity(64);
    a.iter()
        .zip(b.iter())
        .map(|(&va, &vb)| {
            if (program.uses_m1 && !va.is_finite()) || (program.uses_m2 && !vb.is_finite()) {
                return f64::NAN;
            }
            let result = eval_point(&program.code, va, vb, &mut stack);
            if result.is_finite() {
                result
            } else {
                f64::NAN
            }
        })
        .collect()
}

fn query_chunked(
    interpolator: &RegularGridInterpolator<f64>,
    points: &[(f64, f64)],
) -> AppResult<Vec<f64>> {
    let mut out = Vec::with_capacity(points.len());
    for chunk in points.chunks(QUERY_BATCH) {
        out.extend(query_grid(interpolator, chunk)?);
    }
    Ok(out)
}

fn eval_z(
    program: &Program,
    m1: &Grid,
    m2: &Grid,
    xs: &[f64],
    ys: &[f64],
    x_scale: f64,
    y_scale: f64,
) -> AppResult<Vec<f64>> {
    let count = xs.len() * ys.len();
    let mut q1 = Vec::with_capacity(count);
    let mut q2 = Vec::with_capacity(count);
    for &y in ys {
        for &x in xs {
            q1.push((x, y));
            q2.push((x * x_scale, y * y_scale));
        }
    }
    let v1 = if program.uses_m1 {
        query_chunked(&grid_interpolator(m1)?, &q1)?
    } else {
        vec![0.0; count]
    };
    let v2 = if program.uses_m2 {
        query_chunked(&grid_interpolator(m2)?, &q2)?
    } else {
        vec![0.0; count]
    };
    Ok(eval_values(program, &v1, &v2))
}

fn mapped_filtered(coords: &[f64], scale: f64, lo: f64, hi: f64) -> Vec<f64> {
    let mut mapped: Vec<f64> = if scale == 0.0 {
        coords.to_vec()
    } else {
        coords.iter().map(|v| v / scale).collect()
    };
    mapped.sort_by(|a, b| a.total_cmp(b));
    mapped.dedup_by(|a, b| (*a - *b).abs() <= 1e-12);
    filter_coords(&mapped, lo, hi)
}

pub fn combine_by_formula(request: &FormulaCombineRequest) -> AppResult<MapOpResult> {
    if !request.m2_x_scale.is_finite() || !request.m2_y_scale.is_finite() {
        return Err(AppError::new("M2 坐标倍率必须为有限数值"));
    }
    if request.m1.grid.nx < 2
        || request.m1.grid.ny < 2
        || request.m2.grid.nx < 2
        || request.m2.grid.ny < 2
    {
        return Err(AppError::new("参与公式运算的图件网格至少需要 2×2"));
    }
    let program = parse_program(&request.formula)?;
    let kx = request.m2_x_scale;
    let ky = request.m2_y_scale;
    let gx1 = &request.m1.grid.x;
    let gy1 = &request.m1.grid.y;
    let (m1x0, m1x1) = (gx1[0].min(gx1[gx1.len() - 1]), gx1[0].max(gx1[gx1.len() - 1]));
    let (m1y0, m1y1) = (gy1[0].min(gy1[gy1.len() - 1]), gy1[0].max(gy1[gy1.len() - 1]));
    let (m2x0, m2x1) = if kx != 0.0 {
        let a = request.m2.grid.x[0] / kx;
        let b = request.m2.grid.x[request.m2.grid.nx - 1] / kx;
        (a.min(b), a.max(b))
    } else {
        (f64::NEG_INFINITY, f64::INFINITY)
    };
    let (m2y0, m2y1) = if ky != 0.0 {
        let a = request.m2.grid.y[0] / ky;
        let b = request.m2.grid.y[request.m2.grid.ny - 1] / ky;
        (a.min(b), a.max(b))
    } else {
        (f64::NEG_INFINITY, f64::INFINITY)
    };
    let xmin = m1x0.max(m2x0);
    let xmax = m1x1.min(m2x1);
    let ymin = m1y0.max(m2y0);
    let ymax = m1y1.min(m2y1);
    if !(xmax > xmin && ymax > ymin) {
        return Err(AppError::new("M2 缩放后的坐标与 M1 范围没有有效重叠，请检查 kx / ky 倍率"));
    }
    let nx = request.m1.grid.nx.max(request.m2.grid.nx);
    let ny = request.m1.grid.ny.max(request.m2.grid.ny);
    let (xs, ys) = match request.op_type {
        OpType::ByM1Coords => (
            filter_coords(&request.m1.grid.x, xmin, xmax),
            filter_coords(&request.m1.grid.y, ymin, ymax),
        ),
        OpType::ByM2Coords => (
            mapped_filtered(&request.m2.grid.x, kx, xmin, xmax),
            mapped_filtered(&request.m2.grid.y, ky, ymin, ymax),
        ),
        OpType::ByMatrix => (linspace(xmin, xmax, nx), linspace(ymin, ymax, ny)),
    };
    if xs.len() < 2 || ys.len() < 2 {
        return Err(AppError::new("公式结果坐标在重叠区内不足两个点"));
    }
    let grid = Grid {
        x: xs.clone(),
        y: ys.clone(),
        z: eval_z(
            &program,
            &request.m1.grid,
            &request.m2.grid,
            &xs,
            &ys,
            request.m2_x_scale,
            request.m2_y_scale,
        )?,
        nx: xs.len(),
        ny: ys.len(),
    };
    let m1_display = request.m1.display_grid.as_ref().unwrap_or(&request.m1.grid);
    let m2_display = request.m2.display_grid.as_ref().unwrap_or(&request.m2.grid);
    let display_z = eval_z(
        &program,
        m1_display,
        m2_display,
        &xs,
        &ys,
        request.m2_x_scale,
        request.m2_y_scale,
    )?;
    let display_grid = Grid {
        x: xs,
        y: ys,
        z: display_z,
        nx: grid.nx,
        ny: grid.ny,
    };
    if grid.z.iter().all(|value| !value.is_finite()) {
        return Err(AppError::new(
            "公式结果没有有效网格点，请检查公式、M2 坐标倍率与两图范围",
        ));
    }
    let scaled_hull: Vec<(f64, f64)> = if kx != 0.0 && ky != 0.0 {
        request.m2.hull.iter().map(|&(hx, hy)| (hx / kx, hy / ky)).collect()
    } else {
        Vec::new()
    };
    let hull = intersect_hulls(&request.m1.hull, &scaled_hull)
        .unwrap_or_else(|| hull_of_finite(&grid));
    Ok(MapOpResult {
        grid,
        display_grid,
        hull,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::analysis::efficiency::{
        EfficiencyCombineRequest, EfficiencyUnit, combine_efficiency,
    };

    fn plane_grid(
        x0: f64,
        x1: f64,
        y0: f64,
        y1: f64,
        n: usize,
        fx: impl Fn(f64, f64) -> f64,
    ) -> Grid {
        let x: Vec<f64> = (0..n).map(|i| x0 + (x1 - x0) * i as f64 / (n - 1) as f64).collect();
        let y: Vec<f64> = (0..n).map(|i| y0 + (y1 - y0) * i as f64 / (n - 1) as f64).collect();
        let mut z = Vec::with_capacity(n * n);
        for &yv in &y {
            for &xv in &x {
                z.push(fx(xv, yv));
            }
        }
        Grid { x, y, z, nx: n, ny: n }
    }

    fn operand(grid: Grid) -> MapOperand {
        MapOperand {
            grid,
            display_grid: None,
            hull: Vec::new(),
        }
    }

    fn req(
        m1: &MapOperand,
        m2: &MapOperand,
        formula: &str,
        kx: f64,
        ky: f64,
    ) -> FormulaCombineRequest {
        FormulaCombineRequest {
            m1: m1.clone(),
            m2: m2.clone(),
            formula: formula.to_string(),
            m2_x_scale: kx,
            m2_y_scale: ky,
            op_type: OpType::ByM1Coords,
        }
    }

    fn constant_value(expr: &str) -> f64 {
        let program = parse_program(expr).unwrap();
        let mut stack = Vec::new();
        eval_point(&program.code, 0.0, 0.0, &mut stack)
    }

    #[test]
    fn respects_precedence_power_associativity_and_functions() {
        assert!((constant_value("1 + 2 * 3 - 4") - 3.0).abs() < 1e-12);
        assert!((constant_value("-2^2") + 4.0).abs() < 1e-12);
        assert!((constant_value("(-2)^2") - 4.0).abs() < 1e-12);
        assert!((constant_value("2^3^2") - 512.0).abs() < 1e-12);
        assert!((constant_value("2^-2") - 0.25).abs() < 1e-12);
        let mixed = constant_value("sqrt(9) + abs(-3) + min(4, 5) + max(2, 7) + pow(2, 3)");
        assert!((mixed - 25.0).abs() < 1e-12);
        assert!((constant_value(".5 + 1e-2 * 50") - 1.0).abs() < 1e-12);
        assert!((constant_value("pi") - std::f64::consts::PI).abs() < 1e-12);
        assert_eq!(constant_value("m1 * 0 + m2"), 0.0);
    }

    #[test]
    fn evaluates_elementwise_masks_non_finite_and_allows_same_map() {
        let m1 = operand(plane_grid(0.0, 100.0, 0.0, 100.0, 6, |x, y| x + y));
        let m2 = operand(plane_grid(0.0, 100.0, 0.0, 100.0, 6, |x, y| x * y));
        let out = combine_by_formula(&req(&m1, &m2, "0.5*M1 + max(M2, 10)", 1.0, 1.0)).unwrap();
        assert_eq!((out.grid.nx, out.grid.ny), (6, 6));
        for row in 0..6 {
            for col in 0..6 {
                let x = out.grid.x[col];
                let y = out.grid.y[row];
                let expected = 0.5 * (x + y) + (x * y).max(10.0);
                let got = out.grid.z[row * out.grid.nx + col];
                assert!((got - expected).abs() < 1e-6, "got {got}, expected {expected}");
            }
        }

        let m2_zero = operand(plane_grid(0.0, 100.0, 0.0, 100.0, 6, |x, _| x - 40.0));
        let div_out = combine_by_formula(&req(&m1, &m2_zero, "M1 / M2", 1.0, 1.0)).unwrap();
        assert!(div_out.grid.z.iter().any(|v| v.is_finite()));
        assert!(div_out.grid.z.iter().any(|v| !v.is_finite()));

        let self_out = combine_by_formula(&req(&m1, &m1, "2 * M1", 1.0, 1.0)).unwrap();
        for (a, b) in self_out.grid.z.iter().zip(m1.grid.z.iter()) {
            assert!((a - 2.0 * b).abs() < 1e-9);
        }
    }

    #[test]
    fn m2_coordinate_scales_match_efficiency_combine_preset() {
        let base = operand(plane_grid(1000.0, 4000.0, 20.0, 80.0, 6, |x, y| {
            220.0 + (x - 1000.0) * 0.01 - y
        }));
        let aux = operand(plane_grid(0.0, 10000.0, 0.0, 100.0, 20, |x, y| {
            90.0 - x * 0.0002 - y * 0.05
        }));
        let eff = combine_efficiency(&EfficiencyCombineRequest {
            base: base.clone(),
            aux: aux.clone(),
            speed_ratio: 2.0,
            mechanical_efficiency: 0.9,
            efficiency_unit: EfficiencyUnit::Percent,
        })
        .unwrap();
        let formula = combine_by_formula(&FormulaCombineRequest {
            formula: "M1 / (0.9 * (M2 / 100))".into(),
            ..req(&base, &aux, "unused", 2.0, 0.9 / 2.0)
        })
        .unwrap();
        assert_eq!(eff.grid.x, formula.grid.x);
        assert_eq!(eff.grid.y, formula.grid.y);
        for (a, b) in eff.grid.z.iter().zip(formula.grid.z.iter()) {
            assert!((a - b).abs() < 1e-8, "eff={a}, formula={b}");
        }
    }

    #[test]
    fn rejects_bad_syntax_unknown_names_and_deep_nesting() {
        for bad in [
            "M3 + 1",
            "M1 +",
            "M1 2",
            "sin(M1)",
            "1e",
            "1.2.3",
            "M1 ; M2",
            "pow(2)",
            "M1, M2",
        ] {
            assert!(parse_program(bad).is_err(), "expected error for {bad}");
        }
        let deep = format!("{}{}{}", "(".repeat(80), "M1", ")".repeat(80));
        assert!(parse_program(&deep).is_err());

        let m1 = operand(plane_grid(0.0, 10.0, 0.0, 10.0, 3, |x, y| x + y));
        assert!(combine_by_formula(&req(&m1, &m1, "M1 / 0", 1.0, 1.0)).is_err());
        assert!(combine_by_formula(&req(&m1, &m1, "M1", f64::NAN, 1.0)).is_err());
    }

    #[test]
    fn scaled_overlap_uses_scaled_m2_domain_not_unscaled_overlap() {
        // M1 x∈[0,100]，M2 x∈[100,200]，未缩放范围本来无交集；kx=2 后 M2 在输出空间对应 x∈[50,100]。
        let m1 = operand(plane_grid(0.0, 100.0, 0.0, 100.0, 11, |x, y| x + y));
        let m2 = operand(plane_grid(100.0, 200.0, 0.0, 100.0, 11, |x, _| x));
        let out = combine_by_formula(&req(&m1, &m2, "M1 + M2", 2.0, 1.0)).unwrap();
        assert!((out.grid.x[0] - 50.0).abs() < 1e-9, "x0 = {}", out.grid.x[0]);
        assert!((out.grid.x[out.grid.x.len() - 1] - 100.0).abs() < 1e-9);
        // 左上角 (50, 0)：M1 = 50，M2 在 2*50 = 100 处值为 100，和为 150。
        let first = out.grid.z[0];
        assert!((first - 150.0).abs() < 1e-6, "first z = {first}");
        assert!(!out.grid.z.iter().any(|v| !v.is_finite()));
        let hull_xs: Vec<f64> = out.hull.iter().map(|p| p.0).collect();
        if !hull_xs.is_empty() {
            assert!(*hull_xs.iter().min_by(|a, b| a.total_cmp(b)).unwrap() >= 49.99);
            assert!(*hull_xs.iter().max_by(|a, b| a.total_cmp(b)).unwrap() <= 100.01);
        }

        let matrix_out = combine_by_formula(&FormulaCombineRequest {
            op_type: OpType::ByMatrix,
            ..req(&m1, &m2, "M1 + M2", 2.0, 1.0)
        })
        .unwrap();
        assert!((matrix_out.grid.x[0] - 50.0).abs() < 1e-9);
        assert!((matrix_out.grid.x[matrix_out.grid.x.len() - 1] - 100.0).abs() < 1e-9);
    }

    #[test]
    fn unused_operand_nans_are_ignored_but_referenced_nans_propagate() {
        let m1 = operand(plane_grid(0.0, 10.0, 0.0, 10.0, 4, |x, y| x + y));
        let mut bad_m2_grid = plane_grid(0.0, 10.0, 0.0, 10.0, 4, |_, _| f64::NAN);
        bad_m2_grid.z.fill(f64::NAN);
        let m2 = operand(bad_m2_grid);

        // 只用 M1：M2 即使全为 NaN 也不影响结果，并跳过 M2 插值。
        let only_m1 = combine_by_formula(&req(&m1, &m2, "3*M1", 1.0, 1.0)).unwrap();
        assert!(only_m1.grid.z.iter().all(|v| v.is_finite()));
        for (got, base) in only_m1.grid.z.iter().zip(m1.grid.z.iter()) {
            assert!((got - 3.0 * base).abs() < 1e-9);
        }

        // 公式引用了 M2：M2 的缺失应传播，而非静默忽略。
        assert!(combine_by_formula(&req(&m1, &m2, "M1 + M2", 1.0, 1.0)).is_err());
    }
}
