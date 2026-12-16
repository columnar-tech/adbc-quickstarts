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

# Connecting Ruby and XTDB with ADBC

## Instructions

This example uses [XTDB](https://xtdb.com/), an immutable SQL database with built-in time travel that supports Arrow Flight SQL.

> [!TIP]
> If you already have an XTDB instance running, skip the steps to set up and clean up XTDB.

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

### Set up XTDB

1. [Install Docker](https://docs.docker.com/get-started/get-docker/)

1. Start an XTDB instance:

   ```sh
   docker run -d --rm --name xtdb -p 3000:3000 -e XTDB_PASSWORD=password --pull always ghcr.io/xtdb/xtdb
   ```

   The Flight SQL server is enabled by default in XTDB 2.2.0 and later and listens on port 3000.

1. Wait for XTDB to finish starting up (this usually takes about 10 seconds). XTDB is ready when the container logs include the line `Node started`:

   ```sh
   docker logs xtdb
   ```

### Connect to XTDB

1. Install the Flight SQL ADBC driver:

   ```sh
   dbc install --level user flightsql
   ```

1. Customize the Ruby script `main.rb` as needed
   - Change the connection arguments in `database.set_option()`
     - `uri` is the URI of your XTDB Flight SQL server. The host and port will depend on your installation (the default port is 3000). The protocol scheme should be `grpc` or `grpc+tcp`. XTDB's Flight SQL server does not support TLS.
     - `username` and `password` are the username and password of your XTDB user. With the Docker command above, the username is `xtdb` and the password is the value of `XTDB_PASSWORD`.
   - Change the SQL SELECT statement in `connection.query()` if desired

1. Run the Ruby script:

   ```sh
   bundle exec ruby main.rb
   ```

   The output will look something like this:

   ```
   	version
   	 (utf8)
   0	PostgreSQL 16 (XTDB 2.2.0)
   ```

### Clean up

Stop the Docker container running XTDB:

```sh
docker stop xtdb
```
