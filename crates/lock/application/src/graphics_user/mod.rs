use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use lock_core_graphics_user::GraphicsUser as GraphicsUserModel;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum GraphicsUser {
    ProcessUser {
        process_identifier: u32,
        command_text: String,
        control_group_text: String,
    },
    ConsoleUser {
        console_index: u32,
    },
    FramebufferUser {
        device_text: String,
        driver_text: String,
    },
}

impl Layer for GraphicsUser {
    type Layer = ApplicationLayer;
}

impl From<&GraphicsUserModel> for GraphicsUser {
    fn from(graphics_user: &GraphicsUserModel) -> Self {
        match graphics_user.clone() {
            GraphicsUserModel::ProcessUser {
                process_identifier,
                command_text,
                control_group_text,
            } => Self::ProcessUser {
                process_identifier,
                command_text,
                control_group_text,
            },
            GraphicsUserModel::ConsoleUser { console_index } => Self::ConsoleUser { console_index },
            GraphicsUserModel::FramebufferUser {
                device_text,
                driver_text,
            } => Self::FramebufferUser {
                device_text,
                driver_text,
            },
        }
    }
}

impl From<GraphicsUser> for GraphicsUserModel {
    fn from(graphics_user: GraphicsUser) -> Self {
        match graphics_user {
            GraphicsUser::ProcessUser {
                process_identifier,
                command_text,
                control_group_text,
            } => Self::ProcessUser {
                process_identifier,
                command_text,
                control_group_text,
            },
            GraphicsUser::ConsoleUser { console_index } => Self::ConsoleUser { console_index },
            GraphicsUser::FramebufferUser {
                device_text,
                driver_text,
            } => Self::FramebufferUser {
                device_text,
                driver_text,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_user_becomes_the_user_of_the_core_it_was_made_from() {
        let graphics_users = [
            GraphicsUser::ProcessUser {
                process_identifier: 7,
                command_text: String::from("render"),
                control_group_text: String::from("/user.slice"),
            },
            GraphicsUser::ConsoleUser { console_index: 1 },
            GraphicsUser::FramebufferUser {
                device_text: String::from("efi-framebuffer.0"),
                driver_text: String::from("efi-framebuffer"),
            },
        ];

        let round = graphics_users
            .clone()
            .map(GraphicsUserModel::from)
            .map(|graphics_user| GraphicsUser::from(&graphics_user));

        assert_eq!(round, graphics_users);
    }
}
