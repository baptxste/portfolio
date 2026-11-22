pub mod reproduction_study;
pub mod portfolio_website;
pub mod neural_network;
pub mod dimensionality_reduction;

pub use reproduction_study::ReproductionStudyProject;
pub use portfolio_website::PortfolioWebsiteProject;
pub use neural_network::NeuralNetworkProject;
pub use dimensionality_reduction::DimensionalityReductionProject;

pub fn all_projects() -> Vec<crate::components::project_view::ProjectItem> {
    vec![
        reproduction_study::project_data(),
        portfolio_website::project_data(),
        neural_network::project_data(),
        dimensionality_reduction::project_data(),
    ]
}
