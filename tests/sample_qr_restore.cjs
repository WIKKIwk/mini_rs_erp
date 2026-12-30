// Same in-memory PostgreSQL setup as tests/otk_sample_orders.cjs.
const { PGlite } = require('@electric-sql/pglite');
const { readFileSync } = require('node:fs');
const assert = require('node:assert/strict');
const read = path => readFileSync(path, 'utf8');
const restore = read('tools/db/restore_postgres.sh');
const block = tag => restore.split("cat <<'" + tag + "'\n")[1].split('\n' + tag)[0];
const migrations = ['0273_otk_samples', '0275_qolip_samples', '0276_sample_qr_codes']
  .map(name => read('migrations/postgres/' + name + '.sql'));
const schema = `
  CREATE TABLE mini_system_users(role text CONSTRAINT mini_system_users_role_allowed CHECK (true));
  CREATE TABLE mini_items(code text, name text, item_group text);
  CREATE TABLE mini_item_groups(name text, parent_item_group text);
  CREATE TABLE mini_customers(ref text, name text);
  CREATE TABLE mini_customer_items(customer_ref text, item_code text);
  CREATE TABLE mini_apparatus(id text, execution_profile_json jsonb);
  ${migrations[0]}
  ${migrations[1]}
`;
const samples = [
  {
    table: 'mini_otk_samples', prefix: 'OTK',
    columns: 'order_id, actor_ref, request_id, snapshot',
    values: "'zakaz-1', 'otk', $1, '{}'",
    lookup: read('src/db/postgres_production_map/otk/sample.sql'),
    params: qr => ['', qr, 0],
  },
  {
    table: 'mini_qolip_samples', prefix: 'QA',
    columns: 'item_code, warehouse, actor_ref, request_id, snapshot',
    values: "'P1', 'A', 'qolipchi', $1, '{}'",
    lookup: read('src/db/postgres_qolip/samples/history.sql'),
    params: qr => [['A'], '', qr, 0],
  },
];
const save = async (db, s, key) => (await db.query(
  `INSERT INTO ${s.table} (${s.columns}) VALUES (${s.values}) RETURNING id, qr_code`, [key])).rows[0];
const scan = async (db, s, qr) =>
  (await db.query(s.lookup, s.params(qr))).rows.map(r => r.sample.qr);

async function check(db) {
  await db.exec('CREATE ROLE mini_rs_erp;' + schema);
  for (const s of samples) {
    await db.query(`INSERT INTO ${s.table} (${s.columns}) VALUES (${s.values})`, ['legacy']);
  }
  await db.exec(migrations[2] + 'SET ROLE mini_rs_erp;');
  for (const s of samples) {
    s.saved = await save(db, s, 'backed-up');
    assert.match(s.saved.qr_code, new RegExp('^' + s.prefix + '-2-[0-9A-F]{32}$'));
    await assert.rejects(db.query(
      `INSERT INTO ${s.table} (${s.columns}, label_uuid) VALUES (${s.values}, NULL)`, ['bypass']),
      {code: '42501'});
  }
  await db.exec('RESET ROLE');
  const image = await db.dumpDataDir('none');
  const printed = [];
  for (const s of samples) {
    s.lost = await save(db, s, 'after-backup');
    printed.push(s.lost.qr_code);
  }
  // Restoring to an empty cluster can reuse an ID but never resolves a lost label by ID.
  const clone = new PGlite({loadDataDir: image});
  try {
    for (const s of samples) {
      // Physical recovery may advance a sequence via WAL. Force the same
      // next value as a logical dump whose last allocated number was 2.
      await clone.exec(`SELECT setval('${s.table}_id_seq', 2)`);
      const fresh = await save(clone, s, 'independent');
      assert.equal(fresh.id, s.lost.id);
      assert.notEqual(fresh.qr_code, s.lost.qr_code);
      assert.deepEqual(await scan(clone, s, s.lost.qr_code), []);
      assert.deepEqual(await scan(clone, s, s.saved.qr_code), [s.saved.qr_code]);
    }
  } finally {
    await clone.close();
  }

  // Replay the restore script's two SQL blocks around a logical schema restore.
  // Include an allocated number higher than any row for OTK only.
  await db.exec("SELECT setval('mini_otk_samples_id_seq', 42)");
  for (let pass = 0; pass < 2; pass++) {
    await db.exec(`BEGIN;
      ${block('SAVE_SAMPLE_NUMBERS')}
      DROP SCHEMA public CASCADE;
      CREATE SCHEMA public;
      ${schema}
      ${migrations[2]}`);
    for (const s of samples) {
      const token = s.saved.qr_code.split('-')[2];
      for (const [key, uuid] of [['legacy', null], ['backed-up', token]]) {
        await db.query(`INSERT INTO ${s.table} (${s.columns}, label_uuid)
          VALUES (${s.values}, $2::uuid)`, [key, uuid]);
      }
    }
    // A pg_dump script clears the search path before restoring objects.
    await db.exec("SET LOCAL search_path = '';" + block('RESTORE_SAMPLE_NUMBERS') + ' COMMIT;');
    for (const s of samples) {
      const fresh = await save(db, s, 'new');
      assert.equal(Number(fresh.id), (s.prefix === 'OTK' ? 43 : 4) + pass);
      const legacy = s.prefix + '-1';
      assert.deepEqual(await scan(db, s, legacy), [legacy]);
      assert.deepEqual(await scan(db, s, s.saved.qr_code), [s.saved.qr_code]);
      for (const qr of printed) assert.deepEqual(await scan(db, s, qr), []);
      assert.deepEqual(await scan(db, s, fresh.qr_code), [fresh.qr_code]);
      printed.push(fresh.qr_code);
    }
  }
  // A backup predating both tables must remain loadable. A later restore
  // into that empty destination must preserve the archive's higher counter.
  await db.exec(`BEGIN;
    ${block('SAVE_SAMPLE_NUMBERS')}
    DROP SCHEMA public CASCADE;
    CREATE SCHEMA public;
    ${block('RESTORE_SAMPLE_NUMBERS')}
    COMMIT;
    BEGIN;
    ${block('SAVE_SAMPLE_NUMBERS')}
    ${schema}
    ${migrations[2]}
    SELECT setval('mini_otk_samples_id_seq', 99);
    ${block('RESTORE_SAMPLE_NUMBERS')}
    COMMIT;`);
  assert.equal(Number((await save(db, samples[0], 'next')).id), 100);
  assert.equal(Number((await save(db, samples[1], 'next')).id), 1);
  console.log('Sample QR migration, isolated backup and repeated restore passed');
}
const db = new PGlite();
check(db).finally(() => db.close());
