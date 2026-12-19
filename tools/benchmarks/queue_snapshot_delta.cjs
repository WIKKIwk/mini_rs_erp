// Run from the ERP root. All fixtures live in an in-memory PostgreSQL instance.
// tmp=$(mktemp -d)
// npm install --prefix "$tmp" --ignore-scripts @electric-sql/pglite@0.3.14
// git show 2f547f9e:src/db/postgres_production_map/delta_queues.sql > "$tmp/old.sql"
// NODE_PATH="$tmp/node_modules" node tools/benchmarks/queue_snapshot_delta.cjs "$tmp/old.sql"
const { PGlite } = require('@electric-sql/pglite');
const assert = require('node:assert/strict');
const { readFileSync } = require('node:fs');

const read = path => readFileSync(path, 'utf8').trim();
const source = sql => 'SELECT to_jsonb(ds.*) AS data FROM (' + sql + ') AS ds';
const full = source(read('src/db/postgres_production_map/delta_queues.sql'));
const delta = source(read('src/db/postgres_production_map/delta_queue_changes.sql'));
const migration = read('migrations/postgres/0252_queue_snapshot_keys.sql');
const median = values => values.sort((a, b) => a - b)[Math.floor(values.length / 2)];

async function verify(db) {
  const query = async (sql, ...args) => (await db.query(sql, args)).rows.map(r => r.data);
  const load = async () => Object.fromEntries((await query(full)).map(r => [r.id, r.payload]));
  await db.exec(`
    CREATE ROLE mini_rs_erp;
    CREATE ROLE mini_rs_erp_owner NOLOGIN;
    ALTER DEFAULT PRIVILEGES IN SCHEMA public GRANT SELECT,INSERT,UPDATE,DELETE ON TABLES TO mini_rs_erp;
    ALTER DEFAULT PRIVILEGES IN SCHEMA public GRANT USAGE,SELECT,UPDATE ON SEQUENCES TO mini_rs_erp;
    ALTER DEFAULT PRIVILEGES IN SCHEMA public GRANT EXECUTE ON FUNCTIONS TO mini_rs_erp;
    CREATE TABLE mini_queue_sequences(canonical_apparatus_id text PRIMARY KEY,
      revision bigint NOT NULL, order_ids jsonb NOT NULL);
    CREATE TABLE mini_queue_states(canonical_apparatus_id text, order_id text,
      state text NOT NULL, PRIMARY KEY(canonical_apparatus_id,order_id));
    INSERT INTO mini_queue_states SELECT 'apparatus:default:m'||(i%100), 'o'||i, 'pending'
      FROM generate_series(1,100000) AS i;
    INSERT INTO mini_queue_sequences SELECT canonical_apparatus_id, 1, jsonb_agg(order_id ORDER BY order_id)
      FROM mini_queue_states GROUP BY 1;
    ANALYZE mini_queue_sequences;
    ANALYZE mini_queue_states;
  `);
  const update = value => db.query(`UPDATE mini_queue_states SET state=$1
    WHERE canonical_apparatus_id='apparatus:default:m1' AND order_id='o1'`, [value]);
  async function measure(label, readNext) {
    const times = [], sizes = [];
    for (let i = 0; i < 10; i++) {
      const state = i % 2 ? 'pending' : 'in_progress';
      await update(state);
      const start = performance.now();
      const [rows, verifyRows] = await readNext(state);
      times.push(performance.now() - start);
      verifyRows();
      sizes.push(Buffer.byteLength(JSON.stringify(rows)));
    }
    console.log(label, { medianReadMs: median(times.slice(1)), jsonBytes: median(sizes.slice(1)) });
  }

  assert.equal((await load()).cursor, null);
  if (process.argv[2]) {
    const old = source(read(process.argv[2])) + ` ORDER BY CASE
      WHEN pg_typeof(ds.id) IN ('text'::regtype,'varchar'::regtype)
      THEN ds.id::text COLLATE "C" END, ds.id`;
    const stamps = Object.fromEntries((await query(old, '{}')).map(r => [r.id, r.stamp]));
    await measure('previous', async state => {
      const rows = await query(old, JSON.stringify(stamps));
      return [rows, () => {
        assert.equal(rows.length, 1);
        assert.equal(rows[0].payload.o1, state);
        stamps[rows[0].id] = rows[0].stamp;
      }];
    });
  }

  await db.exec(migration);
  await db.exec('SET ROLE mini_rs_erp');
  await assert.rejects(db.exec('DELETE FROM mini_queue_snapshot_keys'), /permission denied/);
  const snapshot = await load();
  const first = snapshot.cursor;
  const changes = () => query(delta, snapshot.cursor);
  await measure('incremental', async value => {
    const rows = await changes();
    return [rows, () => {
      assert.equal(rows.length, 2);
      const row = rows.find(r => r.id !== 'cursor');
      assert.deepEqual(row, {id:'d:apparatus:default:m1', order_id:'o1', payload:value});
      snapshot.cursor = rows.find(r => r.id === 'cursor').payload;
      snapshot['s:apparatus:default:m1'].o1 = value;
    }];
  });
  assert.deepEqual(snapshot, await load());
  const plan = await db.query('EXPLAIN (ANALYZE, COSTS OFF) ' + delta, [first]);
  assert.match(JSON.stringify(plan.rows), /Index Scan using mini_queue_states_pkey/);
  assert.doesNotMatch(JSON.stringify(plan.rows), /Seq Scan on mini_queue_(states|sequences)/);

  await db.exec("BEGIN; DELETE FROM mini_queue_states WHERE order_id='o1'; ROLLBACK;");
  assert.equal((await changes()).length, 1);
  await update('pending');
  assert.equal((await changes()).length, 1);
  await update('paused');
  const xid = (await db.query('SELECT max(writer)::text AS id FROM mini_queue_snapshot_keys')).rows[0].id;
  await db.exec("UPDATE mini_queue_states SET state='completed' WHERE order_id='o2'");
  const high = (await db.query('SELECT pg_snapshot_xmax(pg_current_snapshot())::text AS id')).rows[0].id;
  // Simulate an earlier writer still open when the later writer was visible.
  const delayed = await query(delta, [xid, high, xid].join(':'));
  assert.deepEqual(delayed.filter(r => r.id !== 'cursor').map(r => r.order_id), ['o1']);

  await db.exec(`
    UPDATE mini_queue_states SET order_id='new 😀', canonical_apparatus_id='apparatus:default:m4'
      WHERE order_id='o1';
    DELETE FROM mini_queue_states WHERE order_id='o3';
    UPDATE mini_queue_sequences SET order_ids='["x","y"]' WHERE canonical_apparatus_id='apparatus:default:m2';
    DELETE FROM mini_queue_sequences WHERE canonical_apparatus_id='apparatus:default:m3';
  `);
  for (const row of await changes()) {
    const status = row.id.startsWith('d:');
    const target = status ? snapshot['s:' + row.id.slice(2)] : snapshot;
    const key = status ? row.order_id : row.id;
    if (row.payload === null) delete target[key];
    else target[key] = row.payload;
  }
  assert.deepEqual(snapshot, await load());
  await db.exec("UPDATE mini_queue_states SET state='paused' WHERE canonical_apparatus_id IN ('apparatus:default:m4','apparatus:default:m5','apparatus:default:m6')");
  assert.equal((await changes())[0].id, 'reset');
  snapshot.cursor = (await load()).cursor;
  await db.exec('RESET ROLE; TRUNCATE mini_queue_states');
  assert.equal((await changes())[0].id, 'reset');
  snapshot.cursor = (await load()).cursor;
  await db.exec('BEGIN; SELECT pg_current_xact_id(); COMMIT;'.repeat(4110));
  await db.exec("SELECT setval('mini_queue_snapshot_sweep',255,true); SET ROLE mini_rs_erp;");
  await db.exec("INSERT INTO mini_queue_states VALUES ('apparatus:default:m1','o1','pending')");
  assert.equal((await db.query('SELECT count(*)::int n FROM mini_queue_snapshot_keys')).rows[0].n, 1);
  assert.equal((await changes())[0].id, 'reset');
  snapshot.cursor = (await load()).cursor;
  await update('paused');
  assert.equal((await changes()).find(row => row.order_id === 'o1').payload, 'paused');
  console.log('Full snapshot parity, visibility, rollback, deletion, retention and recovery passed.');
}

const db = new PGlite();
verify(db).catch(error => {
  console.error(error);
  process.exitCode = 1;
}).finally(() => db.close());
