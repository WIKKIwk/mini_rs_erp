// Same in-memory PostgreSQL setup as tests/otk_sample_orders.cjs.
const { PGlite } = require('@electric-sql/pglite');
const { readFileSync } = require('node:fs');
const assert = require('node:assert/strict');
const sql = name => readFileSync('src/db/postgres_qolip/samples/' + name + '.sql', 'utf8');

async function check(db) {
  await db.exec(`
    CREATE ROLE mini_rs_erp;
    CREATE TABLE mini_otk_samples (id bigint, order_id text, actor_ref text, request_id text, snapshot jsonb);
    CREATE TABLE mini_items(code text PRIMARY KEY, name text, item_group text);
    CREATE TABLE mini_item_groups(name text, parent_item_group text);
    CREATE TABLE mini_customers(ref text, name text);
    CREATE TABLE mini_customer_items(customer_ref text, item_code text);
    INSERT INTO mini_item_groups VALUES ('Tayyor mahsulot',''),('Packets','Tayyor mahsulot'),('Film','');
    INSERT INTO mini_items VALUES ('P1','Tea','Packets'),('P2','Tea','Packets'),('R','Raw','Film');
    INSERT INTO mini_customers VALUES ('C','Client');
    INSERT INTO mini_customer_items VALUES ('C','P1');
  `);
  await db.exec(readFileSync('migrations/postgres/0275_qolip_samples.sql','utf8'));
  await db.exec(readFileSync('migrations/postgres/0276_sample_qr_codes.sql','utf8'));
  const products = async (history, warehouses = ['A'], q = '') =>
      (await db.query(sql('products'), [warehouses,history,q,0])).rows;
  const save = async (id, code = 'P1', warehouse = 'A') =>
      (await db.query(sql('create'), [code,warehouse,'worker',id,'Akmal'])).rows;
  const history = async (warehouses, code, qr = null, before = 0) =>
      (await db.query(sql('history'), [warehouses,code,qr,before])).rows.map(r => r.sample);
  await db.exec('SET ROLE mini_rs_erp');
  assert.equal((await products(false)).length,2);
  assert.equal((await products(false,['A'],'client'))[0].item_code,'P1');
  assert.equal((await products(true)).length,0);
  assert.equal((await save('invalid','R')).length,0);
  const first = (await save('one'))[0].qr_code;
  assert.match(first,/^QA-1-[A-F0-9]{32}$/);
  assert.deepEqual(await history(['A'],'','QA-1'),[]);
  assert.equal((await save('one')).length,0);
  assert.equal((await save('one','P2')).length,0);
  const second = (await save('two'))[0].qr_code;
  const secondId = (await history(['A'],'',second))[0].id;
  await save('three','P1','B');
  assert.equal((await products(true)).length,1);
  assert.equal(Number((await products(true))[0].sample_count),2);
  assert.equal((await history(['A'],'P1')).length,2);
  assert.equal((await history(['A'],'P1',null,secondId))[0].qr,first);
  assert.deepEqual(await history(['B'],'',first),[]);
  assert.deepEqual(await history([],'P1'),[]);
  await db.exec("RESET ROLE; UPDATE mini_items SET name='New' WHERE code='P1'");
  const label = (await history(['A'],'',first))[0];
  assert.equal(label.name,'Tea');
  assert.equal(label.customer,'Client');
  assert.equal(label.actor,'Akmal');
  await db.exec("DELETE FROM mini_items WHERE code='P1'");
  assert.equal((await products(true))[0].name,'Tea');
  assert.equal((await history(['A'],'',first))[0].qr,first);
  await db.exec(`
    INSERT INTO mini_items SELECT 'X'||i,'Sample '||i,'Packets' FROM generate_series(1,52) i;
    INSERT INTO mini_qolip_samples(item_code,warehouse,actor_ref,request_id,snapshot)
    SELECT code,'A','m1',code,jsonb_build_object('name',name,'actor','A','customer','')
    FROM mini_items WHERE code LIKE 'X%';
  `);
  const page1 = await products(true);
  assert.equal(page1.length,51);
  const page2 = (await db.query(sql('products'),[['A'],true,'',50])).rows;
  assert.equal(page1[50].item_code,page2[0].item_code);
  assert.equal(page2.length,3);
  console.log('Qolip sample SQL checks passed');
}
const db = new PGlite();
check(db).finally(() => db.close());
