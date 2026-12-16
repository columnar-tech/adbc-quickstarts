# Connecting Python and SingData with ADBC

## Instructions

### Prerequisites

1. [Install uv](https://docs.astral.sh/uv/getting-started/installation/)

2. [Install dbc](https://docs.columnar.tech/dbc/getting_started/installation/)

3. Have a [SingData](https://www.singdata.com/) account with access to a workspace and a virtual cluster.

The preview driver supports Linux and Windows on x86-64 and ARM64, and macOS on Apple Silicon.

### Set up SingData

1. Log into SingData Lakehouse Studio. Under **Management → Workspace**, find your workspace and copy its [JDBC connection string](https://www.singdata.com/documents/jdbc-driver).

2. Record the instance name (the first part of the JDBC hostname), the service endpoint (the hostname without the instance name and the following dot), and the workspace name (the URL path without the leading slash). Use the `virtualCluster` value for the virtual cluster name. If the URL does not specify one, use the name of a virtual cluster you can access in that workspace.

### Connect to SingData

1. Install the SingData ADBC driver:

   ```sh
   dbc install --pre singdata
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

   See the [driver documentation](https://adbc-drivers.org/drivers/singdata/#connecting) for other connection options.

3. Run the Python script:

   ```sh
   uv run main.py
   ```

   The script runs `SELECT 42 AS answer` and prints the result as a PyArrow table.
