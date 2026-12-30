// In-memory PostgreSQL, run from the ERP root:
// tmp=$(mktemp -d)
// npm install --prefix "$tmp" --ignore-scripts @electric-sql/pglite@0.3.14
// NODE_PATH="$tmp/node_modules" node tests/otk_sample_orders.cjs
const { PGlite } = require('@electric-sql/pglite');
const { readFileSync } = require('node:fs');
const assert = require('node:assert/strict');

const sql = name => readFileSync('src/db/postgres_production_map/otk/' + name + '.sql', 'utf8');

async function check(db) {
  await db.exec(`
    CREATE TABLE mini_production_maps (
      id text PRIMARY KEY, order_number text, product_code text, title text,
      code text, map_json jsonb, created_at timestamptz DEFAULT now()
    );
    CREATE TABLE mini_order_document_numbers (order_id text PRIMARY KEY, number text);
    CREATE TABLE mini_apparatus (id text PRIMARY KEY, execution_profile_json jsonb);
    INSERT INTO mini_apparatus VALUES
      ('print','{"operation":"print"}'), ('lam','{"operation":"laminate"}');
    CREATE ROLE mini_rs_erp;
    CREATE TABLE mini_qolip_samples (id bigint, item_code text, warehouse text,
      actor_ref text, request_id text, snapshot jsonb);
    CREATE TABLE mini_otk_samples (
      actor_ref text, request_id text,
      id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY, order_id text NOT NULL,
      snapshot jsonb NOT NULL, created_at timestamptz DEFAULT now()
    );
    INSERT INTO mini_production_maps
    SELECT 'zakaz-'||i, '0791', 'choco', 'Mexxi', 'code',
      jsonb_build_object('id','zakaz-'||i,'title','Mexxi','customer_name','Bayram',
                         'nodes','[{"kind":"apparatus","apparatus_id":"print"}]'::jsonb)
    FROM generate_series(1,3) i;
    INSERT INTO mini_order_document_numbers VALUES ('zakaz-1','2824');
    INSERT INTO mini_otk_samples(order_id,snapshot) VALUES
      ('zakaz-1','{"apparatus":"print"}'),
      ('zakaz-2','{"apparatus":"cut"}'),
      ('zakaz-1','{"apparatus":"lam"}'),
      ('zakaz-4','{"apparatus":"print","title":"Archived","document_order_number":"D-4"}');
  `);
  await db.exec(readFileSync('migrations/postgres/0276_sample_qr_codes.sql', 'utf8'));
  const groups = async (q = '', machine = '', offset = 0) =>
    (await db.query(sql('sample_orders'), [q, machine, offset])).rows;

  // Same display number, separate order IDs. The third order has no samples.
  const all = await groups();
  assert.deepEqual(all.map(r => [r.map_json.id, r.sample_count]), [
    ['zakaz-4', 1], ['zakaz-1', 2], ['zakaz-2', 1],
  ]);
  assert.equal(all[0].document_number, 'D-4');
  assert.equal((await groups('archi'))[0].map_json.title, 'Archived');
  assert.equal((await groups('2824', 'print'))[0].sample_count, 2);
  assert.equal((await groups('bayRAm', 'print')).length, 1);
  assert.equal((await groups('2824', 'cut')).length, 0);
  assert.equal((await groups('0791')).length, 2);
  assert.equal((await db.query(sql('orders'), ['', 'print', 0])).rows.length, 3);
  const history = await db.query(sql('sample'), ['zakaz-1', null, 0]);
  assert.deepEqual(history.rows.map(r => r.sample.qr), ['OTK-3', 'OTK-1']);

  assert.deepEqual(history.rows.map(r => r.sample.operation), ['laminate', 'print']);
  const archived = await db.query(sql('sample'), ['zakaz-4', null, 0]);
  assert.equal(archived.rows[0].sample.title, 'Archived');
  const missing = await db.query(sql('sample'), ['zakaz-2', null, 0]);
  assert.equal(missing.rows[0].sample.qr, 'OTK-2');
  assert.equal(missing.rows[0].sample.operation, null);

  // The 51st result signals that another page exists.
  await db.exec(`
    INSERT INTO mini_otk_samples(order_id,snapshot)
    SELECT 'zakaz-'||i, '{"title":"other","apparatus":"cut"}' FROM generate_series(5,54) i
  `);
  const lookup = async qr =>
    (await db.query(sql('sample'), ['', qr, 0])).rows.map(r => r.sample);
  const latest = (await lookup(null))[0];
  assert.match(latest.qr, /^OTK-54-[A-F0-9]{32}$/);
  assert.deepEqual(await lookup(latest.qr), [latest]);
  assert.deepEqual(await lookup('OTK-54'), []);
  assert.equal((await lookup('OTK-1'))[0].id, '1');
  assert.equal((await groups()).length, 51);
  assert.deepEqual((await groups('', '', 50)).map(r => r.map_json.id),
    ['zakaz-4', 'zakaz-1', 'zakaz-2']);
}

const db = new PGlite();
check(db).finally(() => db.close());
