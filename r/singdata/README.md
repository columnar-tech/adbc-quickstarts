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

# Connecting R and SingData with ADBC

## Instructions

### Prerequisites

1. [Install R](https://www.r-project.org/)

2. [Install dbc](https://docs.columnar.tech/dbc/getting_started/installation/)

3. Install R packages `adbcdrivermanager`, `arrow`, and `tibble`:

    ```r
    install.packages(c("adbcdrivermanager", "arrow", "tibble"))
    ```

4. [Create a SingData account](https://www.singdata.com/) or be able to log in to an existing one.

### Set up SingData

1. Log into SingData Lakehouse Studio and locate a workspace and a virtual cluster you can access.

2. Under **Management → Workspace**, copy the workspace’s [JDBC connection string](https://www.singdata.com/documents/jdbc-driver). Record the instance name (the first part of the hostname), the service endpoint (the rest of the hostname), and the workspace name (the URL path without the leading slash). Use the `virtualCluster` value for the virtual cluster name. If it is not set, use the name of the virtual cluster you located earlier.

### Connect to SingData

1. Install the SingData ADBC driver:

    ```sh
    dbc install --pre singdata
    ```

2. Customize the R script `main.R`:
    - Change the connection arguments in `adbc_database_init()`:
        - Set `singdata.service`, `singdata.workspace`, `singdata.instance`, and `singdata.vcluster` to the values you recorded earlier. Use `https://` before the service endpoint. See the [SingData ADBC driver documentation](https://adbc-drivers.org/drivers/singdata/#connecting) for details.
        - Replace the `username` and `password` placeholders with your SingData credentials.
    - Change the SQL SELECT statement in `read_adbc()`, or keep it as is.

3. Run the R script:

    ```sh
    Rscript main.R
    ```
