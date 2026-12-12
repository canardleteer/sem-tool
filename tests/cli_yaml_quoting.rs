//! SPDX-License-Identifier: Apache-2.0
//! Copyright 2026 canardleteer
//!
//! Licensed under the Apache License, Version 2.0 (the "License");
//! you may not use this file except in compliance with the License.
//! You may obtain a copy of the License at
//!
//! http://www.apache.org/licenses/LICENSE-2.0
//!
//! Unless required by applicable law or agreed to in writing, software
//! distributed under the License is distributed on an "AS IS" BASIS,
//! WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
//! See the License for the specific language governing permissions and
//! limitations under the License.

mod common;

#[test]
fn yaml_version_string_quoting_follows_feature() {
    let expected = if cfg!(feature = "plain-yaml-scalars") {
        "---\nmutated_version: 1.3.0"
    } else {
        "---\nmutated_version: \"1.3.0\""
    };
    common::common_cmd()
        .args(["bump-reset", "1.2.3"])
        .assert()
        .success()
        .stdout(expected);
}

#[test]
fn yaml_version_mapping_keys_follow_feature() {
    let expected = if cfg!(feature = "plain-yaml-scalars") {
        "---\nversions:\n  0.1.2-rc0:\n    - 0.1.2-rc0\npotentially_ambiguous: false"
    } else {
        "---\nversions:\n  \"0.1.2-rc0\":\n    - \"0.1.2-rc0\"\npotentially_ambiguous: false"
    };
    common::common_cmd()
        .args(["sort", "0.1.2-rc0"])
        .assert()
        .success()
        .stdout(expected);
}

#[test]
fn yaml_distinguishes_numeric_components_from_digit_leading_strings() {
    let expected = if cfg!(feature = "plain-yaml-scalars") {
        concat!(
            "---\nmajor: 18446744073709551615\nminor: 2\npatch: 3",
            "\nprerelease_string: 2rc\nprerelease:\n  - kind: Ascii\n    value: 2rc",
            "\nbuild_metadata_string: \"001\"\nbuild-metadata:\n  - kind: Numeric\n    value: \"001\"",
        )
    } else {
        concat!(
            "---\nmajor: 18446744073709551615\nminor: 2\npatch: 3",
            "\nprerelease_string: \"2rc\"\nprerelease:\n  - kind: Ascii\n    value: \"2rc\"",
            "\nbuild_metadata_string: \"001\"\nbuild-metadata:\n  - kind: Numeric\n    value: \"001\"",
        )
    };
    common::common_cmd()
        .args(["explain", "18446744073709551615.2.3-2rc+001"])
        .assert()
        .success()
        .stdout(expected);
}

#[test]
fn yaml_radix_like_identifiers_follow_the_existing_spelling() {
    let cases = [
        ("0b11", "0b11"),
        ("0B11", "0B11"),
        ("0O7", "\"0O7\""),
        ("0Xf", "\"0Xf\""),
        ("0x7fffffffffffffff", "\"0x7fffffffffffffff\""),
        ("0x8000000000000000", "0x8000000000000000"),
        ("0o1000000000000000000000", "0o1000000000000000000000"),
    ];
    for (identifier, plain_mode_spelling) in cases {
        let expected = if cfg!(feature = "plain-yaml-scalars") {
            format!("---\nvalue: {plain_mode_spelling}")
        } else {
            format!("---\nvalue: \"{identifier}\"")
        };
        common::common_cmd()
            .args(["select", "build-metadata", &format!("1.2.3+{identifier}")])
            .assert()
            .success()
            .stdout(expected);
    }
}
