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

require "adbc"

database = ADBC::Database.new

begin
  database.set_option("driver", "singdata")
  database.set_option("singdata.service", ENV.fetch("SINGDATA_SERVICE"))
  database.set_option("singdata.workspace", ENV.fetch("SINGDATA_WORKSPACE"))
  database.set_option("singdata.instance", ENV.fetch("SINGDATA_INSTANCE"))
  database.set_option("singdata.vcluster", ENV.fetch("SINGDATA_VCLUSTER"))
  database.set_option("username", ENV.fetch("SINGDATA_USERNAME"))
  database.set_option("password", ENV.fetch("SINGDATA_PASSWORD"))
  database.set_load_flags(ADBC::LoadFlags::DEFAULT)
  database.init

  database.connect do |connection|
    table, = connection.query("SELECT 42 AS answer")
    puts(table)
  end
ensure
  database.release
end
