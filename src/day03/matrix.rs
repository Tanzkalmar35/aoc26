pub(super) struct Matrix<T> {
    pub(super) rows: usize,
    pub(super) cols: usize,
    pub(super) data: Vec<T>,
}

impl<T> Matrix<T> {
    pub(super) fn new(rows: usize, cols: usize, data: Vec<T>) -> Self {
        assert_eq!(rows * cols, data.len());

        Self {
            rows,
            cols,
            data,
        }
    }

    pub(super) fn get(&self, row: usize, col: usize) -> Option<&T> {
        if row >= self.rows || col >= self.cols {
            return None;
        }

        Some(&self.data[row * self.cols + col])
    }

    pub(super) fn get_mut(&mut self, row: usize, col: usize) -> Option<&mut T> {
        if row >= self.rows || col >= self.cols {
            return None;
        }

        Some(&mut self.data[row * self.cols + col])
    }
}
