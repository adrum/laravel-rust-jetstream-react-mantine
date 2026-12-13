//! Asks which starter kit features to keep, and removes the code for the rest.
//!
//! Code that belongs to a feature sits between `@chisel-{feature}` and `@end-chisel-{feature}`
//! comment lines. Keeping a feature removes the comment lines; leaving it out removes everything
//! between them, and deletes the files that only the feature uses. The command deletes itself
//! when it's done.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use laravel::console::{Choice, Console, command};
use laravel::process::Process;
use serde::Deserialize;

struct Feature {
    key: &'static str,
    label: &'static str,
    selected_by_default: bool,
    files: &'static [&'static str],
    /// A `false` that keeping the feature turns into `true`, for features that start turned off.
    switch: Option<(&'static str, &'static str)>,
}

const AUTH_FEATURES: &[Feature] = &[
    Feature {
        key: "registration",
        label: "Registration",
        selected_by_default: true,
        files: &[
            "src/http/handlers/auth/registrations.rs",
            "resources/js/pages/Auth/Register.tsx",
            "resources/js/routes/register",
            "tests/registration.rs",
        ],
        switch: None,
    },
    Feature {
        key: "email-verification",
        label: "Email verification",
        selected_by_default: true,
        files: &[
            "src/http/handlers/auth/email_verifications.rs",
            "resources/js/pages/Auth/VerifyEmail.tsx",
            "resources/js/routes/verification",
            "tests/email_verification.rs",
        ],
        switch: None,
    },
    Feature {
        key: "2fa",
        label: "Two-factor authentication",
        selected_by_default: true,
        files: &[
            "src/two_factor.rs",
            "src/http/handlers/auth/two_factor_challenges.rs",
            "src/http/handlers/profile/two_factor.rs",
            "src/http/handlers/profile/two_factor_confirmations.rs",
            "src/http/handlers/profile/two_factor_qr_codes.rs",
            "src/http/handlers/profile/two_factor_recovery_codes.rs",
            "src/http/handlers/profile/two_factor_secret_keys.rs",
            "database/migrations/0001_01_01_000003_add_two_factor_columns_to_users_table.rs",
            "resources/js/pages/Auth/TwoFactorChallenge.tsx",
            "resources/js/pages/Profile/Partials/TwoFactorAuthenticationForm.tsx",
            "resources/js/routes/two-factor",
            "tests/two_factor.rs",
        ],
        switch: None,
    },
    Feature {
        key: "passkeys",
        label: "Passkeys",
        selected_by_default: true,
        files: &[
            "resources/js/Components/PasskeyVerify.tsx",
            "resources/js/pages/Profile/Partials/ManagePasskeysForm.tsx",
            "resources/js/routes/passkey",
            "tests/passkeys.rs",
        ],
        switch: None,
    },
    Feature {
        key: "terms",
        label: "Terms of service & privacy policy",
        selected_by_default: false,
        files: &[
            "src/http/handlers/privacy_policy.rs",
            "src/http/handlers/terms_of_service.rs",
            "resources/markdown",
            "resources/js/pages/PrivacyPolicy.tsx",
            "resources/js/pages/TermsOfService.tsx",
            "resources/js/routes/policy",
            "resources/js/routes/terms",
            "tests/legal.rs",
        ],
        switch: Some((
            "pub const TERMS_AND_PRIVACY_POLICY: bool = false;",
            "pub const TERMS_AND_PRIVACY_POLICY: bool = true;",
        )),
    },
];

const JETSTREAM_FEATURES: &[Feature] = &[
    Feature {
        key: "teams",
        label: "Teams",
        selected_by_default: true,
        files: &[
            "src/mail.rs",
            "src/models/membership.rs",
            "src/models/team.rs",
            "src/models/team_invitation.rs",
            "src/http/handlers/current_team.rs",
            "src/http/handlers/team_invitations.rs",
            "src/http/handlers/team_members.rs",
            "src/http/handlers/teams.rs",
            "database/migrations/2025_03_21_025431_create_teams_table.rs",
            "database/migrations/2025_03_21_025432_create_team_user_table.rs",
            "database/migrations/2025_03_21_025433_create_team_invitations_table.rs",
            "resources/views/mail/team-invitation.html",
            "resources/js/pages/Teams",
            "resources/js/routes/current-team",
            "resources/js/routes/team-invitations",
            "resources/js/routes/team-members",
            "resources/js/routes/teams",
            "tests/create_team.rs",
            "tests/delete_team.rs",
            "tests/invite_team_member.rs",
            "tests/leave_team.rs",
            "tests/remove_team_member.rs",
            "tests/team_settings.rs",
            "tests/update_team_member_role.rs",
            "tests/update_team_name.rs",
        ],
        switch: None,
    },
    Feature {
        key: "api",
        label: "API tokens",
        selected_by_default: true,
        files: &[
            "src/http/guards.rs",
            "src/http/handlers/api_tokens.rs",
            "src/models/personal_access_token.rs",
            "database/migrations/2025_03_21_025431_create_personal_access_tokens_table.rs",
            "resources/js/pages/API",
            "resources/js/routes/api-tokens",
            "tests/api_token_permissions.rs",
            "tests/create_api_token.rs",
            "tests/delete_api_token.rs",
        ],
        switch: None,
    },
    Feature {
        key: "profile-photos",
        label: "Profile photos",
        selected_by_default: false,
        files: &[
            "src/http/handlers/profile/profile_photos.rs",
            "resources/js/routes/current-user-photo",
            "tests/profile_photos.rs",
        ],
        switch: Some((
            "pub const PROFILE_PHOTOS: bool = false;",
            "pub const PROFILE_PHOTOS: bool = true;",
        )),
    },
    Feature {
        key: "account-deletion",
        label: "Account deletion",
        selected_by_default: true,
        files: &[
            "src/http/handlers/profile/current_user.rs",
            "resources/js/pages/Profile/Partials/DeleteUserForm.tsx",
            "resources/js/routes/current-user",
            "tests/delete_account.rs",
        ],
        switch: None,
    },
];

/// Code that stays while any of the features does.
const SHARED_SECTIONS: &[(&str, &[&str], &[&str])] = &[
    (
        "email-verification-or-2fa-or-passkeys",
        &["email-verification", "2fa", "passkeys"],
        &[],
    ),
    ("2fa-or-passkeys", &["2fa", "passkeys"], &[]),
    (
        "profile-photos-or-email-verification",
        &["profile-photos", "email-verification"],
        &[],
    ),
    // Team roles also name the permissions that API tokens may have.
    ("teams-or-api", &["teams", "api"], &["src/jetstream.rs"]),
];

/// npm packages that only a feature uses.
const NPM_PACKAGES: &[(&str, &str)] = &[("passkeys", "@laravel/passkeys")];

/// Where features have code, besides their own files.
const SOURCES: &[&str] = &[
    "Cargo.toml",
    "src",
    "tests",
    "database",
    "resources/js",
    "resources/views",
];

const EXTENSIONS: &[&str] = &["rs", "toml", "ts", "tsx", "html"];

#[derive(Default, Deserialize)]
struct Answers {
    auth_features: Option<Vec<String>>,
    jetstream_features: Option<Vec<String>>,
}

/// Choose which starter kit features to keep.
#[command("install:features")]
pub async fn install_features(
    /// The features to keep as JSON, instead of asking, such as
    /// `{"auth_features": ["registration"], "jetstream_features": ["teams", "api"]}`.
    #[arg(long)]
    answers: Option<String>,
    /// Don't uninstall npm packages or reformat the frontend with npm.
    #[arg(long)]
    no_node: bool,
    console: &mut Console,
) -> laravel::Result<()> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));

    let answers: Answers = match &answers {
        Some(json) => serde_json::from_str(json)?,
        None => Answers::default(),
    };

    let mut selected = BTreeSet::new();
    selected.extend(
        ask(
            console,
            "Which authentication features would you like to enable?",
            AUTH_FEATURES,
            answers.auth_features,
        )
        .await?,
    );
    selected.extend(
        ask(
            console,
            "Which Jetstream features would you like to enable?",
            JETSTREAM_FEATURES,
            answers.jetstream_features,
        )
        .await?,
    );

    for feature in AUTH_FEATURES.iter().chain(JETSTREAM_FEATURES) {
        let keep = selected.contains(feature.key);

        if keep && let Some((off, on)) = feature.switch {
            replace_in_sources(&root, off, on)?;
        }

        apply_section(&root, feature.key, keep, feature.files)?;
    }

    for (section, features, files) in SHARED_SECTIONS {
        let keep = features.iter().any(|feature| selected.contains(*feature));

        apply_section(&root, section, keep, files)?;
    }

    for (feature, package) in NPM_PACKAGES {
        if selected.contains(*feature) {
            continue;
        }

        if no_node {
            remove_lines_containing(&root.join("package.json"), &format!("\"{package}\":"))?;
        } else {
            run(console, &root, ["npm", "uninstall", package]).await?;
        }
    }

    // The command's work is done, so it leaves with the code it removed.
    remove_lines_containing(&root.join("src/console/mod.rs"), "mod install_features;")?;
    delete(&root.join("src/console/install_features.rs"))?;

    run(console, &root, ["cargo", "fmt"]).await?;

    if !no_node {
        run(console, &root, ["npm", "run", "check:fix"]).await?;
    }

    console.success("Your features are installed. Run `cargo build` to build the application without the rest.");

    Ok(())
}

async fn ask(
    console: &mut Console,
    question: &str,
    features: &[Feature],
    answer: Option<Vec<String>>,
) -> laravel::Result<Vec<String>> {
    if let Some(answer) = answer {
        return Ok(answer);
    }

    let defaults: Vec<String> = features
        .iter()
        .filter(|feature| feature.selected_by_default)
        .map(|feature| feature.key.to_owned())
        .collect();

    Ok(console
        .multiselect(
            question,
            features
                .iter()
                .map(|feature| Choice::new(feature.key.to_owned(), feature.label)),
        )
        .default(defaults)
        .await?)
}

/// Keeps a section's code without its markers, or removes the code and the section's files.
fn apply_section(root: &Path, section: &str, keep: bool, files: &[&str]) -> laravel::Result<()> {
    if !keep {
        for file in files {
            delete(&root.join(file))?;
        }
    }

    for path in source_files(root)? {
        let content = std::fs::read_to_string(&path)?;
        let stripped = strip_section(&content, section, keep);

        if stripped != content {
            std::fs::write(&path, stripped)?;
        }
    }

    Ok(())
}

/// The content without the section's marker lines, and without the code between them too unless
/// it's kept.
pub fn strip_section(content: &str, section: &str, keep: bool) -> String {
    let start = format!("@chisel-{section}");
    let end = format!("@end-chisel-{section}");
    let mut inside = false;
    let mut lines = Vec::new();

    for line in content.split_inclusive('\n') {
        if has_marker(line, &start) {
            inside = true;
        } else if has_marker(line, &end) {
            inside = false;
        } else if keep || !inside {
            lines.push(line);
        }
    }

    lines.concat()
}

/// Whether the line has the marker, and not a longer one that starts with it.
fn has_marker(line: &str, marker: &str) -> bool {
    line.match_indices(marker).any(|(index, _)| {
        let preceded = line[..index].ends_with('-');
        let followed = line[index + marker.len()..]
            .chars()
            .next()
            .is_some_and(|next| next.is_ascii_alphanumeric() || next == '-');

        !preceded && !followed
    })
}

fn source_files(root: &Path) -> laravel::Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    let mut pending: Vec<PathBuf> = SOURCES.iter().map(|source| root.join(source)).collect();

    while let Some(path) = pending.pop() {
        if path.is_dir() {
            for entry in std::fs::read_dir(&path)? {
                pending.push(entry?.path());
            }
        } else if path
            .extension()
            .and_then(|extension| extension.to_str())
            .is_some_and(|extension| EXTENSIONS.contains(&extension))
        {
            files.push(path);
        }
    }

    Ok(files)
}

fn replace_in_sources(root: &Path, from: &str, to: &str) -> laravel::Result<()> {
    for path in source_files(root)? {
        let content = std::fs::read_to_string(&path)?;

        if content.contains(from) {
            std::fs::write(&path, content.replace(from, to))?;
        }
    }

    Ok(())
}

fn remove_lines_containing(path: &Path, needle: &str) -> laravel::Result<()> {
    let content = std::fs::read_to_string(path)?;
    let kept: String = content
        .split_inclusive('\n')
        .filter(|line| !line.contains(needle))
        .collect();

    std::fs::write(path, kept)?;

    Ok(())
}

/// Deletes a file or directory, and the directories it leaves empty.
fn delete(path: &Path) -> laravel::Result<()> {
    if path.is_dir() {
        std::fs::remove_dir_all(path)?;
    } else if path.exists() {
        std::fs::remove_file(path)?;
    }

    let mut parent = path.parent();

    while let Some(directory) = parent {
        let empty = std::fs::read_dir(directory).is_ok_and(|mut entries| entries.next().is_none());

        if !empty {
            break;
        }

        std::fs::remove_dir(directory)?;
        parent = directory.parent();
    }

    Ok(())
}

async fn run<const N: usize>(console: &mut Console, root: &Path, command: [&str; N]) -> laravel::Result<()> {
    console.step(command.join(" "));

    Process::new(command).path(root).run().await?.ensure_successful()?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::strip_section;

    const SOURCE: &str =
        "a\n// @chisel-teams\nb\n// @end-chisel-teams\n// @chisel-teams-or-api\nc\n// @end-chisel-teams-or-api\nd\n";

    #[test]
    fn keeping_a_section_removes_only_its_markers() {
        assert_eq!(
            strip_section(SOURCE, "teams", true),
            "a\nb\n// @chisel-teams-or-api\nc\n// @end-chisel-teams-or-api\nd\n"
        );
    }

    #[test]
    fn leaving_a_section_out_removes_its_code() {
        assert_eq!(
            strip_section(SOURCE, "teams", false),
            "a\n// @chisel-teams-or-api\nc\n// @end-chisel-teams-or-api\nd\n"
        );
        assert_eq!(
            strip_section(SOURCE, "teams-or-api", false),
            "a\n// @chisel-teams\nb\n// @end-chisel-teams\nd\n"
        );
    }

    #[test]
    fn jsx_markers_are_recognized() {
        let source = "<div>\n{/* @chisel-api */}\n<Api />\n{/* @end-chisel-api */}\n</div>\n";

        assert_eq!(strip_section(source, "api", false), "<div>\n</div>\n");
    }
}
