#![forbid(unsafe_code)]
//! SigmaOS Matplotlib integration: figure and plot configuration management.
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum MatplotlibError {
    #[error("figure not found: {0}")]
    FigureNotFound(String),
    #[error("invalid subplot index: {0}")]
    InvalidSubplot(usize),
    #[error("invalid dpi: {0}")]
    InvalidDpi(u32),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum PlotType {
    Line,
    Scatter,
    Bar,
    Histogram,
    Heatmap,
    BoxPlot,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Subplot {
    pub plot_type: PlotType,
    pub xlabel: String,
    pub ylabel: String,
    pub title: String,
}
impl Subplot {
    pub fn new(plot_type: PlotType, title: &str, xlabel: &str, ylabel: &str) -> Self {
        Self {
            plot_type,
            title: title.into(),
            xlabel: xlabel.into(),
            ylabel: ylabel.into(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MplFigure {
    pub id: String,
    pub rows: u32,
    pub cols: u32,
    pub dpi: u32,
    pub subplots: Vec<Subplot>,
    pub figsize: (f32, f32),
}
impl MplFigure {
    pub fn new(id: &str, rows: u32, cols: u32, dpi: u32) -> Result<Self, MatplotlibError> {
        if dpi == 0 || dpi > 1200 {
            return Err(MatplotlibError::InvalidDpi(dpi));
        }
        Ok(Self {
            id: id.into(),
            rows,
            cols,
            dpi,
            subplots: vec![],
            figsize: (10.0, 6.0),
        })
    }
    pub fn add_subplot(&mut self, s: Subplot) -> Result<(), MatplotlibError> {
        if self.subplots.len() >= (self.rows * self.cols) as usize {
            return Err(MatplotlibError::InvalidSubplot(self.subplots.len()));
        }
        self.subplots.push(s);
        Ok(())
    }
    pub fn with_figsize(mut self, w: f32, h: f32) -> Self {
        self.figsize = (w, h);
        self
    }
}

pub struct MatplotlibManager {
    figures: Vec<MplFigure>,
}
impl MatplotlibManager {
    pub fn new() -> Self {
        Self { figures: vec![] }
    }
    pub fn add_figure(&mut self, f: MplFigure) {
        self.figures.push(f);
    }
    pub fn get_figure(&self, id: &str) -> Result<&MplFigure, MatplotlibError> {
        self.figures
            .iter()
            .find(|f| f.id == id)
            .ok_or_else(|| MatplotlibError::FigureNotFound(id.into()))
    }
    pub fn list_figures(&self) -> &[MplFigure] {
        &self.figures
    }
}
impl Default for MatplotlibManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_create_figure_with_subplot_aaa() {
        // Arrange
        let mut mgr = MatplotlibManager::new();
        let mut fig = MplFigure::new("fig1", 1, 2, 100).unwrap();
        // Act
        fig.add_subplot(Subplot::new(PlotType::Line, "Sales", "Month", "Revenue"))
            .unwrap();
        fig.add_subplot(Subplot::new(PlotType::Bar, "Units", "Product", "Count"))
            .unwrap();
        mgr.add_figure(fig);
        // Assert
        assert_eq!(mgr.get_figure("fig1").unwrap().subplots.len(), 2);
    }
    #[test]
    fn test_subplot_overflow_aaa() {
        // Arrange
        let mut fig = MplFigure::new("fig2", 1, 1, 72).unwrap();
        fig.add_subplot(Subplot::new(PlotType::Scatter, "Plot", "X", "Y"))
            .unwrap();
        // Act - try to add more than 1x1
        let result = fig.add_subplot(Subplot::new(PlotType::Heatmap, "Extra", "A", "B"));
        // Assert
        assert!(matches!(result, Err(MatplotlibError::InvalidSubplot(_))));
    }
    #[test]
    fn test_figsize_aaa() {
        // Arrange
        let fig = MplFigure::new("fig3", 2, 2, 150)
            .unwrap()
            .with_figsize(14.0, 10.0);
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

    #[test]
    fn test_figure_grid_dimensions_preserved_aaa() {
        // Arrange / Act
        let f = MplFigure::new("f1", 2, 3, 100).unwrap();
        // Assert
        assert_eq!(f.rows, 2);
        assert_eq!(f.cols, 3);
        assert_eq!(f.dpi, 100);
    }

    #[test]
    fn test_full_subplot_grid_accepted_aaa() {
        // Arrange
        let mut f = MplFigure::new("f2", 1, 2, 72).unwrap();
        // Act
        f.add_subplot(Subplot::new(PlotType::Line, "t", "x", "y"))
            .unwrap();
        f.add_subplot(Subplot::new(PlotType::Bar, "t2", "x", "y"))
            .unwrap();
        // Assert
        assert_eq!(f.subplots.len(), 2);
    }

    #[test]
    fn test_figure_not_found_error_aaa() {
        // Arrange
        let mgr = MatplotlibManager::new();
        // Act / Assert
        assert!(matches!(
            mgr.get_figure("ghost"),
            Err(MatplotlibError::FigureNotFound(_))
        ));
    }

    #[test]
    fn test_dpi_boundary_values_aaa() {
        // Arrange / Act / Assert
        assert!(MplFigure::new("f", 1, 1, 1200).is_ok());
        assert!(matches!(
            MplFigure::new("f", 1, 1, 1201),
            Err(MatplotlibError::InvalidDpi(1201))
        ));
    }

    #[test]
    fn test_subplot_fields_preserved_aaa() {
        // Arrange / Act
        let s = Subplot::new(PlotType::Heatmap, "Title", "X", "Y");
        // Assert
        assert_eq!(s.title, "Title");
        assert_eq!(s.xlabel, "X");
        assert_eq!(s.ylabel, "Y");
        assert_eq!(s.plot_type, PlotType::Heatmap);
    }
}
