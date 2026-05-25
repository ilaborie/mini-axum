# Demo example test suite — run against a FRESHLY started server.
# The rabbit pool starts with 2 rabbits (RabbitPool::default), and these
# tests deliberately drain it, so a second run on the same server instance
# would fail on the first pulls. Restart `examples/demo` before each run:
#   cargo run --example demo
#   hurl --test demo-test.hurl

# 0. Hello world
GET http://localhost:3000/
HTTP 200
[Asserts]
body == "Hello World!"


# 1. Mood - method extractor
GET    http://localhost:3000/mood
HTTP 200
[Asserts]
body contains "Curious"

DELETE http://localhost:3000/mood
HTTP 200
[Asserts]
body contains "Consfused"

POST   http://localhost:3000/mood
HTTP 200
[Asserts]
body contains "Wow"


# 1. The hat - JSON extractor
POST http://localhost:3000/hat
[
  123,
  "rabbit",
  null,
  true
]
HTTP 200
[Asserts]
body contains "id: None"
body contains "String(\"rabbit\")"


# 2. A hat - multiple extractors
POST http://localhost:3000/hats/3
[
  123,
  "rabbit",
  null,
  true
]
HTTP 200
[Asserts]
body contains "id: Some("
body contains "3,"
body contains "String(\"rabbit\")"


# 4. Rabbit - State extractor
# Pool has 2 rabbits: the first two pulls succeed, the rest run dry.
POST http://localhost:3000/hats/2/rabbit
HTTP 200
[Asserts]
header "content-type" == "application/json"
body == "\"🐰\""

POST http://localhost:3000/hats/2/rabbit
HTTP 200
[Asserts]
header "content-type" == "application/json"
body == "\"🐰\""

POST http://localhost:3000/hats/2/rabbit
HTTP 404
[Asserts]
body == "Rejection MissingRabbit"

POST http://localhost:3000/hats/2/rabbit
HTTP 404
[Asserts]
body == "Rejection MissingRabbit"
