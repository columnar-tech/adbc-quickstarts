# Copyright 2026 Columnar Technologies Inc.
#
# Licensed under the Apache License, Version 2.0 (the "License");
# you may not use this file except in compliance with the License.
# You may obtain a copy of the License at
#
#     http://www.apache.org/licenses/LICENSE-2.0
#
# Unless required by applicable law or agreed to in writing, software
# distributed under the License is distributed on an "AS IS" BASIS,
# WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
# See the License for the specific language governing permissions and
# limitations under the License.

# /// script
# requires-python = ">=3.10"
# dependencies = ["adbc-driver-manager>=1.9.0", "pyarrow>=20.0.0"]
# ///

from adbc_driver_manager import dbapi

with (
    dbapi.connect(
        driver="postgresql",
        db_kwargs={
            "uri": "postgresql://admin:quest@localhost:8812/qdb",
            "adbc.postgresql.type_resolver_mode": "builtin",
        },
    ) as connection,
    connection.cursor(adbc_stmt_kwargs={"adbc.postgresql.use_copy": False}) as cursor,
):
    cursor.execute("SELECT version()")
    table = cursor.fetch_arrow_table()

print(table)
