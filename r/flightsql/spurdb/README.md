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

# Connecting R and SpurDB with ADBC

## Instructions

This example uses [SpurDB](https://github.com/onehouseinc/SpurDB/), an open-source database on object storage for AI agents that supports Arrow Flight SQL.

> [!TIP]
> If you already have a SpurDB server running, skip the steps to set up and clean up SpurDB.

### Prerequisites

1. [Install R](https://www.r-project.org/)

1. [Install dbc](https://docs.columnar.tech/dbc/getting_started/installation/)

1. Install R packages `adbcdrivermanager`, `arrow`, and `tibble`:

   ```r
   install.packages(c("adbcdrivermanager", "arrow", "tibble"))
   ```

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

1. Customize the R script `main.R` as needed
   - Change the connection arguments in `adbc_database_init()`
     - `uri` is the URI of your SpurDB server. The host and port will depend on your installation (the default Arrow Flight SQL port is `8815`).
   - Change the SQL SELECT statement in `read_adbc()` if desired

1. Run the R script:

   ```sh
   Rscript main.R
   ```

   The output will look something like this:

   ```
   # A tibble: 1 × 1
     result
      <int>
   1      2
   ```

### Clean up

Stop the Docker container running SpurDB.

```sh
docker stop spurdb
```
