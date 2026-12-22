use std::fmt;

#[derive(Debug)]
enum CellType { STRING, INT, FLOAT, UNSET, NAN }

impl Default for CellType {
    fn default() -> Self { Self::STRING }
}

#[derive(Debug, Default, Clone)]
struct CellError {
    code: u8,
    msg: String,
}

#[derive(Debug, Clone)]
enum Value {
    Empty,
    Number(f64),
    Text(String),
    Bool(bool),
    Error(CellError),
}

impl Default for Value {
    fn default() -> Self { Self::Empty }
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match &self {
            Value::Empty => Ok(()),
            Value::Text(s) => fmt::Display::fmt(s, f),
            Value::Number(n) => fmt::Display::fmt(n, f),
            Value::Bool(b) => fmt::Display::fmt(b, f),
            Value::Error(e) => write!(f, "{}: {}", e.code, e.msg)
        }
    }
}


#[derive(Debug, Default, Clone)]
struct Cell {
    val: Value,
    formula: Option<String>,
}


impl fmt::Display for Cell {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match &self.formula {
            Some(src) => write!(f, "{{val: {}, formula: {}}}", self.val, src),
            None => write!(f, "{{val: {}}}", self.val)
        }
    }
}


struct Page {
    name: String,
    sheet: Vec<Cell>,
    rows: usize,
    cols: usize,

}

impl fmt::Display for Page {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "Page: '{}' is {} x {} (row x col)", self.name, self.rows, self.cols)
    }
}

impl Default for Page {
    fn default() -> Self {
        Page {
            name: String::from("untitled"),
            sheet: vec![Cell::default(); 128 * 128],
            rows: 128,
            cols: 128,
        }
    }
}

impl Page {
    fn new(rows: usize, cols: usize) -> Self {
        let sheet = vec![Cell::default(); rows * cols];
        Self { name: String::from("untitled"), sheet, rows, cols}
    }

    fn size(&self) -> usize {
        self.rows * self.cols
    }

    fn get_idx(&self, row: usize, col: usize) -> usize {
        row * (self.cols) + col
    }

    fn get_cell(&mut self, idx: usize) -> &mut Cell {
        &mut self.sheet[idx]
    }

    fn _to_idx(&self, s: String) -> Option<usize> {
        let i = s.find(|c: char| c.is_ascii_digit()).unwrap();
        let (chars, row) = s.split_at(i);

        let mut col = 0;
        for (i, c) in chars.chars().rev().enumerate() {
            col += (c.to_ascii_uppercase() as u8 - 64) as usize * 26usize.pow(i as u32);
        }
        col -= 1;
        let out = (row.parse::<usize>().unwrap() - 1) * (self.cols) + col;
        if out >= self.size() { None }
        else { Some(out) }

    }

    fn _get_col(&self, idx: usize, s: &mut String) {
        let col = idx % self.cols;
        let mut n = col + 1;
        while n > 0 {
            n -= 1;
            let ch = (((n % 26) as u8) + 65) as char;
            s.insert(0, ch);
            n /= 26;
        }
    }

    fn _to_coord(&self, idx: usize) -> Option<String> {
        if idx >= self.size() { return None }
        let row = idx / self.cols + 1;
        let mut col = String::new();
        self._get_col(idx, &mut col);
        Some(format!("{}{}", col.to_ascii_uppercase(), row))
    }
}

fn main() {
    let row_size = 10;
    let col_size = 100;
    let mut pg = Page::new(row_size, col_size);

    for c in &mut pg.sheet {
        c.val = Value::Number(rand::random::<f64>() * 100.0)
    }

    println!("{}", pg);
    println!();

    for i in 0..pg.size() {
        print!("{} ", i);
        assert_eq!(i, pg._to_idx(pg._to_coord(i).unwrap()).unwrap());
    }
    println!();
}
