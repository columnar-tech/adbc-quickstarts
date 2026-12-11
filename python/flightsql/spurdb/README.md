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

# Connecting Python and SpurDB with ADBC

## Instructions

This example uses [SpurDB](https://github.com/onehouseinc/SpurDB/), an open-source database on object storage for AI agents that supports Arrow Flight SQL.

> [!TIP]
> If you already have a SpurDB server running, skip the steps to set up and clean up SpurDB.

### Prerequisites

1. [Install uv](https://docs.astral.sh/uv/getting-started/installation/)

1. [Install dbc](https://docs.columnar.tech/dbc/getting_started/installation/)

### Set up SpurDB

1. [Install Docker](https://docs.docker.com/get-started/get-docker/)

1. Build the SpurDB 0.1.0 image from the upstream Dockerfile.

   ```sh
   docker build --target runtime -t spurdb \
     https://github.com/onehouseinc/SpurDB.git#575bcb7c470cb3c21fb4689136ad403ff2ce543a
   ```

1. Start the SpurDB server.

   ```sh
   docker run -d --rm --name spurdb -p 127.0.0.1:8815:8815 spurdb
   ```

### Connect to SpurDB

1. Install the Flight SQL ADBC driver:

   ```sh
   dbc install flightsql
   ```

1. Customize the Python script `main.py` as needed
   - Change the connection arguments in `db_kwargs`
     - `uri` is the URI of your SpurDB server. The host and port will depend on your installation (the default Arrow Flight SQL port is `8815`).
   - Change the SQL SELECT statement in `cursor.execute()` if desired

1. Run the Python script:

   ```sh
   uv run main.py
   ```

   The output will look something like this:

   ```
   pyarrow.Table
   result: int32
   ----
   result: [[2]]
   ```

### Clean up

Stop the Docker container running SpurDB.

```sh
docker stop spurdb
```
