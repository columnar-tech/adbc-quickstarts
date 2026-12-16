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

# Connecting C++ and SingData with ADBC

## Instructions

### Prerequisites

1. [Install Pixi](https://pixi.prefix.dev/latest/)

2. [Install dbc](https://docs.columnar.tech/dbc/getting_started/installation/)

3. Have a [SingData](https://www.singdata.com/) account with access to a workspace and a virtual cluster.

The preview driver supports Linux and Windows on x86-64 and ARM64, and macOS on Apple Silicon.

### Set up SingData

1. Log into SingData Lakehouse Studio. Under **Management → Workspace**, find your workspace and copy its [JDBC connection string](https://www.singdata.com/documents/jdbc-driver).

2. Record the instance name (the first part of the JDBC hostname), the service endpoint (the hostname without the instance name and the following dot), and the workspace name (the URL path without the leading slash). Use the `virtualCluster` value for the virtual cluster name. If the URL does not specify one, use the name of a virtual cluster you can access in that workspace.

### Connect to SingData

1. Install the SingData ADBC driver:

    ```sh
    dbc install --level user --pre singdata
    ```

2. Set the connection details you recorded and your SingData username and password as environment variables:

    ```sh
    export SINGDATA_SERVICE='https://<your-service-endpoint>'
    export SINGDATA_WORKSPACE='<your-workspace>'
    export SINGDATA_INSTANCE='<your-instance>'
    export SINGDATA_VCLUSTER='<your-virtual-cluster>'
    export SINGDATA_USERNAME='<your-username>'
    export SINGDATA_PASSWORD='<your-password>'
    ```

3. Build and run the C++ program:

    Using Make:

    ```sh
    pixi run make
    ./singdata_demo
    ```

    Or using CMake:

    ```sh
    pixi run cmake -B build
    pixi run cmake --build build
    ./build/singdata_demo
    ```

    The query `SELECT 42 AS answer` returns one row with the value `42`.

### Clean up

With Make

```sh
pixi run make clean
```

With CMake

```sh
rm -rf build
```
