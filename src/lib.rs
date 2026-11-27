#![forbid(unsafe_code)]
//! SigmaOS Matplotlib integration: figure and plot configuration management.
use thiserror::Error;
use serde::{Deserialize, Serialize};

#[derive(Debug, Error)]
pub enum MatplotlibError {
    #[error("figure not found: {0}")] FigureNotFound(String),
    #[error("invalid subplot index: {0}")] InvalidSubplot(usize),
    #[error("invalid dpi: {0}")] InvalidDpi(u32),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum PlotType { Line, Scatter, Bar, Histogram, Heatmap, BoxPlot }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Subplot {
    pub plot_type: PlotType, pub xlabel: String, pub ylabel: String, pub title: String,
}
impl Subplot {
    pub fn new(plot_type: PlotType, title: &str, xlabel: &str, ylabel: &str) -> Self {
        Self { plot_type, title: title.into(), xlabel: xlabel.into(), ylabel: ylabel.into() }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MplFigure {
    pub id: String, pub rows: u32, pub cols: u32, pub dpi: u32,
    pub subplots: Vec<Subplot>, pub figsize: (f32, f32),
}
impl MplFigure {
    pub fn new(id: &str, rows: u32, cols: u32, dpi: u32) -> Result<Self, MatplotlibError> {
        if dpi == 0 || dpi > 1200 { return Err(MatplotlibError::InvalidDpi(dpi)); }
        Ok(Self { id: id.into(), rows, cols, dpi, subplots: vec![], figsize: (10.0, 6.0) })
    }
    pub fn add_subplot(&mut self, s: Subplot) -> Result<(), MatplotlibError> {
        if self.subplots.len() >= (self.rows * self.cols) as usize {
            return Err(MatplotlibError::InvalidSubplot(self.subplots.len()));
        }
        self.subplots.push(s); Ok(())
    }
    pub fn with_figsize(mut self, w: f32, h: f32) -> Self { self.figsize = (w, h); self }
}

pub struct MatplotlibManager { figures: Vec<MplFigure> }
impl MatplotlibManager {
    pub fn new() -> Self { Self { figures: vec![] } }
    pub fn add_figure(&mut self, f: MplFigure) { self.figures.push(f); }
    pub fn get_figure(&self, id: &str) -> Result<&MplFigure, MatplotlibError> {
        self.figures.iter().find(|f| f.id == id).ok_or_else(|| MatplotlibError::FigureNotFound(id.into()))
    }
    pub fn list_figures(&self) -> &[MplFigure] { &self.figures }
}
impl Default for MatplotlibManager { fn default() -> Self { Self::new() } }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_create_figure_with_subplot_aaa() {
        // Arrange
        let mut mgr = MatplotlibManager::new();
        let mut fig = MplFigure::new("fig1", 1, 2, 100).unwrap();
        // Act
        fig.add_subplot(Subplot::new(PlotType::Line, "Sales", "Month", "Revenue")).unwrap();
        fig.add_subplot(Subplot::new(PlotType::Bar, "Units", "Product", "Count")).unwrap();
        mgr.add_figure(fig);
        // Assert
        assert_eq!(mgr.get_figure("fig1").unwrap().subplots.len(), 2);
    }
    #[test]
    fn test_subplot_overflow_aaa() {
        // Arrange
        let mut fig = MplFigure::new("fig2", 1, 1, 72).unwrap();
        fig.add_subplot(Subplot::new(PlotType::Scatter, "Plot", "X", "Y")).unwrap();
        // Act - try to add more than 1x1
        let result = fig.add_subplot(Subplot::new(PlotType::Heatmap, "Extra", "A", "B"));
        // Assert
        assert!(matches!(result, Err(MatplotlibError::InvalidSubplot(_))));
    }
    #[test]
    fn test_figsize_aaa() {
        // Arrange
        let fig = MplFigure::new("fig3", 2, 2, 150).unwrap().with_figsize(14.0, 10.0);
        // Act + Assert
        assert_eq!(fig.figsize, (14.0, 10.0));
    }
    #[test]
    fn test_invalid_dpi_aaa() {
        // Arrange / Act
        let result = MplFigure::new("fig4", 1, 1, 0);
        // Assert
        assert!(matches!(result, Err(MatplotlibError::InvalidDpi(0))));
    }
}
