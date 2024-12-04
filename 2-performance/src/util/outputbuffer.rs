use crate::util::color::Color;
use crate::util::vector::Vector;
use bmp::{px, Image, Pixel};
use std::fs::File;
use std::io::Write;
use std::path::{Path, PathBuf};

#[derive(Clone)]
pub struct OutputBuffer {
    buffer: Vec<Vec<Vector>>,
    backup_location: PathBuf,
    needs_backup: bool, // Flag to track if backup is needed
}

impl OutputBuffer {
    pub fn new(backup_location: impl AsRef<Path>) -> Self {
        Self {
            buffer: Vec::new(),
            backup_location: backup_location.as_ref().to_path_buf(),
            needs_backup: false,
        }
    }

    /// Pre-size the buffer efficiently
    pub fn presize(&mut self, width: usize, height: usize) {
        self.buffer = vec![vec![Vector::default(); width]; height];
    }

    /// Create a buffer with specific size
    pub fn with_size(width: usize, height: usize, backup_location: impl AsRef<Path>) -> Self {
        let mut res = Self::new(backup_location);
        res.presize(width, height);
        res
    }

    /// Create an OutputBuffer from an existing buffer
    pub fn from_buffer(buffer: Vec<Vec<Vector>>, backup_location: impl AsRef<Path>) -> Self {
        Self {
            buffer,
            backup_location: backup_location.as_ref().to_path_buf(),
            needs_backup: false,
        }
    }

    pub fn to_bmp(&self) -> Image {
        let height = self.buffer.len();
        let width = if height > 0 { self.buffer[0].len() } else { 0 };

        let mut img = Image::new(width as u32, height as u32);

        for (y, row) in self.buffer.iter().enumerate() {
            for (x, vector) in row.iter().enumerate() {
                let color: &Color = &(*vector).into(); // Precompute color once per pixel
                img.set_pixel(x as u32, y as u32, px!(color.r, color.g, color.b));
            }
        }

        img
    }


    pub fn set_at(&mut self, x: usize, y: usize, color: Vector) {
        self.buffer[y][x] = color;
        self.needs_backup = true;
    }


    pub fn flush_backup(&mut self) {
        if self.needs_backup {
            let mut f = File::create(&self.backup_location).unwrap_or_else(|err| {
                Self::unlikely_backup_error(err);
            });

            for row in &self.buffer {
                for column in row {
                    write!(f, "{}, {}, {};", column.x, column.y, column.z).unwrap();
                }
                writeln!(f).unwrap();
            }
            self.needs_backup = false;
        }
    }

    /// Handle unlikely backup errors (cold path)
    #[cold]
    fn unlikely_backup_error(err: std::io::Error) -> ! {
        panic!("Failed to create backup file: {}", err);
    }
}

impl Vector {
    pub fn zero() -> Self {
        Vector::repeated(0f64)
    }
}

