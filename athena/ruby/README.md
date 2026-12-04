<!--
Copyright 2026 Columnar Technologies Inc.

Licensed under the Apache License, Version 2.0 (the "License");
you may not use this file except in compliance with the License.
You may obtain a copy of the License at

    http://www.apache.org/licenses/LICENSE-2.0

Unless required by applicable law or agreed to in writing, software
distributed under the License is distributed on an "AS IS" BASIS,
WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
See the License for the specific language governing permissions and
limitations under the License.
-->

# Connecting Ruby and Amazon Athena with ADBC

## Instructions

### Prerequisites

1. [Install Ruby](https://www.ruby-lang.org/)

1. [Install dbc](https://docs.columnar.tech/dbc/getting_started/installation/)

1. Ensure the native Arrow GLib and ADBC GLib libraries required by `red-adbc`
   are installed and discoverable. If `bundle install` reports missing `arrow`,
   `arrow-glib`, or `adbc-glib`, use the platform-specific commands below.

   <details>
   <summary>macOS with Homebrew</summary>

   ```sh
   brew install apache-arrow-glib apache-arrow-adbc-glib
   ```

   </details>

   <details>
   <summary>Debian/Ubuntu</summary>

   ```sh
   sudo apt install libarrow-glib-dev libadbc-glib-dev
   ```

   </details>

   <details>
   <summary>RHEL-compatible distributions</summary>

   ```sh
   sudo dnf install arrow-glib-devel adbc-glib-devel
   ```

   </details>

   <details>
   <summary>Windows with RubyInstaller/MSYS2 UCRT64</summary>

   ```sh
   pacman -S --needed mingw-w64-ucrt-x86_64-arrow mingw-w64-ucrt-x86_64-arrow-adbc-glib
   ```

   If you use a different MSYS2 environment, adjust the package prefix to match
   it; for example, use `mingw-w64-x86_64-*` from the MINGW64 shell.

   </details>

1. Install Ruby dependencies:

   ```sh
   bundle install
   ```

   If you have multiple Ruby installations, ensure `ruby` and `bundle` resolve
   to the same installation before running this command.

1. [Install the AWS CLI](https://aws.amazon.com/cli/)

1. [Create an AWS account](https://aws.amazon.com/) or be able to log in to an existing one

### Set Up Athena

1. Log into the [AWS Console](https://console.aws.amazon.com/). Record the region name (in the upper-right corner). (If your AWS account uses single sign-on (SSO), the URL to log in to the console may be different, e.g. it may instead be https://(example).awsapps.com/start/.)
1. Create an Athena workgroup or locate an existing one. (For example, Amazon provides instructions to [create a workgroup](https://docs.aws.amazon.com/athena/latest/ug/creating-workgroups.html).) The workgroup can use Athena engine version 3 or [DuckDB](https://docs.aws.amazon.com/athena/latest/ug/duckdb-workgroups.html). Record the workgroup name.
1. Ensure that the workgroup has a [query result location](https://docs.aws.amazon.com/athena/latest/ug/query-results-specify-location-workgroup.html) or uses [managed query results](https://docs.aws.amazon.com/athena/latest/ug/managed-results.html).
1. Configure the AWS CLI:

   ```sh
   aws sso configure         # If you have never logged in before
   export AWS_PROFILE=<...>  # This comes from `sso configure`.
                             # Or use `aws configure list-profiles`
   ```

1. Run this command in your terminal to log in with the AWS CLI:

   ```sh
   aws sso login             # This will open the browser
   ```

### Connect to Athena

1. Install the Athena ADBC driver:

   ```sh
   dbc install --level user athena
   ```

1. Customize the Ruby script `main.rb`
   - Change the connection arguments in `database.set_option()`
     - Change the value of `athena.aws.region` to match the region name you recorded in the earlier step
     - Change the value of `athena.work_group` to match the workgroup name you recorded in the earlier step
   - Change the SQL SELECT statement in `connection.query()`, or keep it as is

1. Run the Ruby script:

   ```sh
   bundle exec ruby main.rb
   ```
