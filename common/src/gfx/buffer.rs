use super::Position;
use super::color::Color;

use core::fmt;
// use alloc::vec::Vec;

#[derive(Debug, Clone, Copy)]
pub struct Resolution {
    pub width: usize,
    pub height: usize,
}

impl Resolution {
    #[inline]
    pub fn new(width: usize, height: usize) -> Self {
        Self { width, height }
    }

    #[inline]
    pub fn as_tup(&self) -> (usize, usize) {
        (self.width, self.height)
    }

    #[inline]
    pub fn num_pixels(&self) -> usize {
        self.width * self.height
    }

    #[inline]
    fn check_position(&self, x: usize, y: usize) -> bool {
        x < self.width && y < self.height
    }
}

impl From<(usize, usize)> for Resolution {
    fn from((width, height): (usize, usize)) -> Self {
        Self::new(width, height)
    }
}

pub struct Buffer<T> {
    pub frame: T,
    pub res: Resolution,
    pitch: usize,
}

impl<T> fmt::Debug for Buffer<T>
where
    T: AsRef<[Color]>,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let frame = self.frame.as_ref();

        f.debug_struct("Buffer")
            .field("frame_ptr", &frame.as_ptr())
            .field("frame_len", &frame.len())
            .field("res", &self.res)
            .field("pitch", &self.pitch)
            .finish()
    }
}

pub type BufferRef<'a> = Buffer<&'a mut [Color]>;

impl<T> Buffer<T>
where
    T: AsRef<[Color]> + AsMut<[Color]>,
{
    pub fn new(res: Resolution, pitch: usize, frame: T) -> Self {
        Self { res, pitch, frame }
    }

    pub fn as_ref(&mut self) -> BufferRef<'_> {
        Buffer::new(self.res, self.pitch, self.frame.as_mut())
    }

    #[inline]
    pub fn set_pixel(&mut self, pos: Position, color: Color) {
        self.res
            .check_position(pos.x, pos.y)
            .then(|| unsafe { self.set_pixel_unchecked(pos, color) });
    }

    #[inline]
    pub fn get_pixel(&self, x: usize, y: usize) -> Option<Color> {
        self.res
            .check_position(x, y)
            .then(|| unsafe { self.get_pixel_unchecked(x, y) })
    }

    #[inline]
    pub fn blend_pixel(&mut self, pos: Position, color: Color) {
        self.res
            .check_position(pos.x, pos.y)
            .then(|| unsafe { self.blend_pixel_unchecked(pos, color) });
    }

    #[inline]
    pub fn resize(&mut self, res: Resolution) {
        self.res = res;
    }

    pub fn blackout(&mut self) {
        self.fill(Color::new(0, 0, 0, 255));
    }

    pub fn whiteout(&mut self) {
        self.fill(Color::new(255, 255, 255, 255));
    }

    pub fn success(&mut self) {
        self.fill(Color::new(0, 255, 0, 255));
    }

    pub fn error(&mut self) {
        self.fill(Color::new(255, 0, 0, 255));
    }

    pub fn warning(&mut self) {
        self.fill(Color::new(255, 255, 0, 255));
    }

    pub fn fill(&mut self, color: Color) {
        for y in 0..self.res.height {
            for x in 0..self.res.width {
                unsafe {
                    self.set_pixel_unchecked(Position::new(x, y), color);
                }
            }
        }
    }

    pub fn test1(&mut self) {
        for y in 0..self.res.height {
            for x in 0..self.res.width {
                unsafe {
                    self.set_pixel_unchecked(
                        Position::new(x, y),
                        Color::new((x % 255) as u8, (y % 255) as u8, 255, 255),
                    );
                }
            }
        }
    }

    pub fn test2(&mut self) {
        for y in 0..self.res.height {
            for x in 0..self.res.width {
                let rx = (x % 255) as u8;
                let gy = (y % 255) as u8;
                let b = 255u8.saturating_sub(rx).saturating_sub(gy);

                unsafe {
                    self.set_pixel_unchecked(Position::new(x, y), Color::new(rx, gy, b, 255));
                }
            }
        }
    }

    #[inline]
    unsafe fn get_pixel_unchecked(&self, x: usize, y: usize) -> Color {
        self.frame.as_ref()[y * self.pitch + x]
    }

    #[inline]
    unsafe fn set_pixel_unchecked(&mut self, pos: Position, color: Color) {
        self.frame.as_mut()[pos.y * self.pitch + pos.x] = color;
    }

    #[inline]
    unsafe fn blend_pixel_unchecked(&mut self, pos: Position, color: Color) {
        unsafe {
            let resultant = color.blend(self.get_pixel_unchecked(pos.x, pos.y));
            self.set_pixel_unchecked(pos, resultant);
        }
    }
}
// impl<'a> Buffer<'a> {
//     pub fn new(res: Resolution, pitch: usize, frame: &'a mut [u32]) -> Self {
//         Self {
//             width: res.width,
//             height: res.height,
//             pitch,
//             frame,
//         }
//     }
//
//     #[inline]
//     pub fn set_pixel(&mut self, pos: Position, color: Color) {
//         if self.check_position(pos.x, pos.y) {
//             self.set_pixel_unchecked(pos, color);
//         }
//     }
//
//     #[inline]
//     pub fn get_pixel(&self, x: usize, y: usize) -> Option<Color> {
//         if !self.check_position(x, y) {
//             return None;
//         }
//         Some(self.get_pixel_unchecked(x, y))
//     }
//
//     #[inline]
//     pub fn blend_pixel(&mut self, pos: Position, color: Color) {
//         if self.check_position(pos.x, pos.y) {
//             self.blend_pixel_unchecked(pos, color);
//         }
//     }
//
//     #[inline]
//     pub fn resize(&mut self, x: usize, y: usize) {
//         self.width = x;
//         self.height = y;
//     }
//
//     pub fn blackout(&mut self) {
//         for x in 0..self.width {
//             for y in 0..self.height {
//                 self.set_pixel(Position::new(x, y), Color::new(0, 0, 0, 0));
//             }
//         }
//     }
//
//     pub fn success(&mut self) {
//         for x in 0..self.width {
//             for y in 0..self.height {
//                 self.set_pixel(Position::new(x, y), Color::new(0, 255, 0, 255));
//             }
//         }
//     }
//
//     pub fn error(&mut self) {
//         for x in 0..self.width {
//             for y in 0..self.height {
//                 self.set_pixel(Position::new(x, y), Color::new(255, 0, 0, 255));
//             }
//         }
//     }
//
//     pub fn warning(&mut self) {
//         for x in 0..self.width {
//             for y in 0..self.height {
//                 self.set_pixel(Position::new(x, y), Color::new(255, 255, 0, 255));
//             }
//         }
//     }
//
//     pub fn test1(&mut self) {
//         for x in 0..self.width {
//             for y in 0..self.height {
//                 self.set_pixel(
//                     Position::new(x, y),
//                     Color::new((x % 255) as u8, (y % 255) as u8, 255, 255),
//                 );
//             }
//         }
//     }
//
//     pub fn test2(&mut self) {
//         for y in 0..self.height {
//             for x in 0..self.width {
//                 let rx = (x % 255) as u8;
//                 let gy = (y % 255) as u8;
//
//                 let b = 255u8.saturating_sub(rx).saturating_sub(gy);
//
//                 self.set_pixel(Position::new(x, y), Color::new(rx, gy, b, 255));
//             }
//         }
//     }
//
//     #[inline]
//     fn check_position(&self, x: usize, y: usize) -> bool {
//         if x < self.width && y < self.height {
//             return true;
//         }
//         false
//     }
//
//     #[inline]
//     fn get_pixel_unchecked(&self, x: usize, y: usize) -> Color {
//         Color::from_u32(self.frame[y * self.pitch + x])
//     }
//
//     #[inline]
//     fn set_pixel_unchecked(&mut self, pos: Position, color: Color) {
//         self.frame[pos.y * self.pitch + pos.x] = color.to_u32();
//     }
//
//     #[inline]
//     fn blend_pixel_unchecked(&mut self, pos: Position, color: Color) {
//         let resultant = color.blend(self.get_pixel_unchecked(pos.x, pos.y));
//         self.set_pixel_unchecked(pos, resultant);
//     }
// }

// impl fmt::Debug for Buffer<'_> {
//     fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
//         f.debug_struct("Buffer")
//             .field("width", &self.width)
//             .field("height", &self.height)
//             .field("pitch", &self.pitch)
//             .field("frame", &self.frame.as_ptr())
//             .finish()
//     }
// }
