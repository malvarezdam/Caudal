-- Prueba de seguridad entre usuarios. Se ejecuta en el SQL Editor.
-- No deja datos: todo se revierte al final.
-- Correcto: "Success. No rows returned". Cualquier fallo aparece como error.

begin;

do $$
declare
  a constant uuid := '00000000-0000-4000-8000-00000000000a';
  b constant uuid := '00000000-0000-4000-8000-00000000000b';
  x constant uuid := '00000000-0000-4000-8000-0000000000aa';
  claims_a constant text := '{"sub":"00000000-0000-4000-8000-00000000000a","role":"authenticated"}';
  claims_b constant text := '{"sub":"00000000-0000-4000-8000-00000000000b","role":"authenticated"}';
  user_tables constant text[] := array[
    'profiles', 'accounts', 'categories', 'tags', 'transactions',
    'transaction_splits', 'contacts', 'debts', 'debt_installments',
    'debt_payments', 'recurring_rules', 'budgets', 'goals',
    'goal_contributions', 'assets', 'trades', 'price_alerts',
    'category_rules', 'transaction_templates', 'attachments'
  ];
  shared_tables constant text[] := array['asset_prices', 'fx_rates'];
  t text;
  n bigint;
  seq_before bigint;
  seq_after bigint;
  row_data jsonb;
begin
  -- Ninguna tabla pública puede quedar sin RLS.
  select count(*) into n from pg_tables
    where schemaname = 'public' and not rowsecurity;
  if n <> 0 then raise exception 'FALLO: % tablas sin RLS', n; end if;

  -- Toda tabla de usuario debe estar en esta prueba.
  select count(*) into n from information_schema.columns
    where table_schema = 'public' and column_name = 'user_id'
      and table_name <> all (user_tables);
  if n <> 0 then raise exception 'FALLO: % tablas de usuario sin probar', n; end if;

  insert into auth.users (id, email) values
    (a, 'caudal-rls-a@example.invalid'), (b, 'caudal-rls-b@example.invalid');

  insert into public.profiles (id, user_id, updated_at) values (a, a, '0001');
  insert into public.accounts (id, user_id, updated_at, name, currency) values (x, a, '0001', 'c', 'USD');
  insert into public.categories (id, user_id, updated_at, name) values (x, a, '0001', 'c');
  insert into public.tags (id, user_id, updated_at, name) values (x, a, '0001', 't');
  insert into public.transactions (id, user_id, updated_at, amount, currency, occurred_on) values (x, a, '0001', 1, 'USD', '2026-01-01');
  insert into public.transaction_splits (id, user_id, updated_at, transaction_id, amount) values (x, a, '0001', x, 1);
  insert into public.contacts (id, user_id, updated_at, name) values (x, a, '0001', 'c');
  insert into public.debts (id, user_id, updated_at, direction, principal, currency) values (x, a, '0001', 'i_owe', 1, 'USD');
  insert into public.debt_installments (id, user_id, updated_at, debt_id, due_on, amount) values (x, a, '0001', x, '2026-01-01', 1);
  insert into public.debt_payments (id, user_id, updated_at, debt_id, amount, paid_on) values (x, a, '0001', x, 1, '2026-01-01');
  insert into public.recurring_rules (id, user_id, updated_at, frequency, starts_on, amount, currency) values (x, a, '0001', 'monthly', '2026-01-01', 1, 'USD');
  insert into public.budgets (id, user_id, updated_at, amount, currency) values (x, a, '0001', 1, 'USD');
  insert into public.goals (id, user_id, updated_at, name, target_amount, currency) values (x, a, '0001', 'g', 1, 'USD');
  insert into public.goal_contributions (id, user_id, updated_at, goal_id, amount, contributed_on) values (x, a, '0001', x, 1, '2026-01-01');
  insert into public.assets (id, user_id, updated_at, name, currency) values (x, a, '0001', 'a', 'USD');
  insert into public.trades (id, user_id, updated_at, asset_id, kind, traded_on, currency) values (x, a, '0001', x, 'buy', '2026-01-01', 'USD');
  insert into public.price_alerts (id, user_id, updated_at, asset_id, direction, target_price) values (x, a, '0001', x, 'above', 1);
  insert into public.category_rules (id, user_id, updated_at, pattern, category_id) values (x, a, '0001', 'uber', x);
  insert into public.transaction_templates (id, user_id, updated_at, name, currency) values (x, a, '0001', 'Café', 'USD');
  insert into public.attachments (id, user_id, updated_at, transaction_id, file_name, mime_type, size_bytes, storage_path) values (x, a, '0001', x, 'boleta.jpg', 'image/jpeg', 10, a::text || '/' || x::text);

  foreach t in array user_tables loop
    execute format('select to_jsonb(r) from public.%I r where user_id = $1', t)
      into row_data using a;
    if row_data is null then raise exception 'FALLO: % sin fila de prueba', t; end if;
    row_data := jsonb_set(row_data, '{id}', to_jsonb(gen_random_uuid()));

    -- Otro usuario no ve, no cambia, no borra y no suplanta.
    perform set_config('request.jwt.claims', claims_b, true);
    perform set_config('role', 'authenticated', true);

    execute format('select count(*) from public.%I', t) into n;
    if n <> 0 then raise exception 'FALLO: B ve filas de A en %', t; end if;

    execute format('update public.%I set updated_at = ''9999''', t);
    get diagnostics n = row_count;
    if n <> 0 then raise exception 'FALLO: B modifica filas de A en %', t; end if;

    begin
      execute format('delete from public.%I', t);
      raise exception 'FALLO: DELETE permitido en %', t using errcode = 'P0001';
    exception when insufficient_privilege then null;
    end;

    begin
      execute format(
        'insert into public.%I select * from jsonb_populate_record(null::public.%I, $1)', t, t
      ) using row_data;
      raise exception 'FALLO: B inserta como A en %', t using errcode = 'P0001';
    exception when insufficient_privilege then null;
    end;

    -- Sin sesión no hay acceso.
    perform set_config('request.jwt.claims', '', true);
    perform set_config('role', 'anon', true);
    begin
      execute format('select count(*) from public.%I', t) into n;
      raise exception 'FALLO: anon lee %', t using errcode = 'P0001';
    exception when insufficient_privilege then null;
    end;

    -- El dueño ve, actualiza y no regala sus filas.
    perform set_config('request.jwt.claims', claims_a, true);
    perform set_config('role', 'authenticated', true);

    execute format('select count(*) from public.%I', t) into n;
    if n <> 1 then raise exception 'FALLO: A no ve su fila en %', t; end if;

    execute format('select server_seq from public.%I', t) into seq_before;

    execute format('update public.%I set updated_at = ''0002''', t);
    get diagnostics n = row_count;
    if n <> 1 then raise exception 'FALLO: A no actualiza %', t; end if;

    execute format('select server_seq from public.%I', t) into seq_after;
    if seq_after <= seq_before then
      raise exception 'FALLO: cursor sin avanzar en %', t;
    end if;

    -- Gana el último cambio: lo antiguo o repetido se ignora.
    execute format('update public.%I set updated_at = ''0001''', t);
    get diagnostics n = row_count;
    if n <> 0 then raise exception 'FALLO: cambio antiguo aceptado en %', t; end if;
    execute format('update public.%I set updated_at = ''0002''', t);
    get diagnostics n = row_count;
    if n <> 0 then raise exception 'FALLO: cambio repetido aceptado en %', t; end if;

    begin
      execute format('update public.%I set updated_at = ''0003'', user_id = $1', t) using b;
      raise exception 'FALLO: A entrega su fila en %', t using errcode = 'P0001';
    exception when insufficient_privilege then null;
    end;

    perform set_config('role', 'none', true);
    perform set_config('request.jwt.claims', '', true);
  end loop;

  -- Datos de mercado: lectura con sesión, escritura solo del worker.
  foreach t in array shared_tables loop
    perform set_config('request.jwt.claims', claims_a, true);
    perform set_config('role', 'authenticated', true);

    execute format('select count(*) from public.%I', t) into n;

    begin
      execute format('delete from public.%I', t);
      raise exception 'FALLO: DELETE permitido en %', t using errcode = 'P0001';
    exception when insufficient_privilege then null;
    end;

    begin
      if t = 'fx_rates' then
        insert into public.fx_rates (base, quote, rate_on, rate)
          values ('USD', 'EUR', '2026-01-01', 1);
      else
        insert into public.asset_prices (provider, symbol, price_on, price, currency)
          values ('eodhd', 'X', '2026-01-01', 1, 'USD');
      end if;
      raise exception 'FALLO: usuario escribe en %', t using errcode = 'P0001';
    exception when insufficient_privilege then null;
    end;

    perform set_config('request.jwt.claims', '', true);
    perform set_config('role', 'anon', true);
    begin
      execute format('select count(*) from public.%I', t) into n;
      raise exception 'FALLO: anon lee %', t using errcode = 'P0001';
    exception when insufficient_privilege then null;
    end;

    perform set_config('role', 'none', true);
  end loop;

  -- Las funciones y el registro del worker no están al alcance de los usuarios.
  perform set_config('request.jwt.claims', claims_a, true);
  perform set_config('role', 'authenticated', true);
  begin
    perform * from public.held_symbols();
    raise exception 'FALLO: un usuario lista los símbolos de todos' using errcode = 'P0001';
  exception when insufficient_privilege then null;
  end;
  begin
    perform * from public.currencies_in_use();
    raise exception 'FALLO: un usuario lista las monedas de todos' using errcode = 'P0001';
  exception when insufficient_privilege then null;
  end;
  begin
    select count(*) into n from public.price_runs;
    raise exception 'FALLO: un usuario lee price_runs' using errcode = 'P0001';
  exception when insufficient_privilege then null;
  end;
  perform set_config('role', 'none', true);

  -- El worker ve el símbolo de A una sola vez. A es el dueño: sus acciones van a EODHD.
  insert into private.eodhd_owner (user_id) values (a);
  insert into public.assets (id, user_id, updated_at, name, currency, provider, provider_symbol)
    values (gen_random_uuid(), b, '0001', 'Apple', 'USD', 'eodhd', 'AAPL.US'),
           (gen_random_uuid(), a, '0001', 'Apple', 'USD', 'eodhd', 'aapl.us');
  select count(*) into n from public.held_symbols() h where upper(h.symbol) = 'AAPL.US';
  if n <> 1 then raise exception 'FALLO: held_symbols repite símbolos (%)', n; end if;

  -- Las acciones que solo tiene B no se piden a EODHD; sus criptos sí.
  insert into public.assets (id, user_id, updated_at, name, currency, provider, provider_symbol)
    values (gen_random_uuid(), b, '0001', 'Solo B', 'USD', 'eodhd', 'SOLOB.US'),
           (gen_random_uuid(), b, '0001', 'Cripto B', 'USD', 'coingecko', 'solo-b');
  select count(*) into n from public.held_symbols() h where upper(h.symbol) = 'SOLOB.US';
  if n <> 0 then raise exception 'FALLO: el worker pide a EODHD acciones que no son del dueño'; end if;
  select count(*) into n from public.held_symbols() h where h.symbol = 'solo-b';
  if n <> 1 then raise exception 'FALLO: el worker no pide las criptos de otros usuarios'; end if;
  delete from public.assets where provider_symbol in ('SOLOB.US', 'solo-b');

  -- Solo el dueño lee los precios de EODHD; los de criptos los leen todos.
  insert into public.asset_prices (provider, symbol, price_on, price, currency) values
    ('eodhd', 'RLS.US', '2026-01-01', 1, 'USD'),
    ('coingecko', 'rls-cripto', '2026-01-01', 1, 'USD');
  perform set_config('request.jwt.claims', claims_a, true);
  perform set_config('role', 'authenticated', true);
  select count(*) into n from public.asset_prices where symbol in ('RLS.US', 'rls-cripto');
  if n <> 2 then raise exception 'FALLO: el dueño ve % de 2 precios', n; end if;
  perform set_config('request.jwt.claims', claims_b, true);
  select count(*) into n from public.asset_prices where symbol = 'RLS.US';
  if n <> 0 then raise exception 'FALLO: otro usuario ve precios de EODHD'; end if;
  select count(*) into n from public.asset_prices where symbol = 'rls-cripto';
  if n <> 1 then raise exception 'FALLO: otro usuario no ve precios de criptos'; end if;
  begin
    insert into private.eodhd_owner (user_id) values (b);
    raise exception 'FALLO: un usuario se declara dueño de EODHD' using errcode = 'P0001';
  exception when insufficient_privilege then null;
  end;
  perform set_config('role', 'none', true);

  -- Un comprobante no puede apuntar a la carpeta de otro usuario.
  begin
    insert into public.attachments (id, user_id, updated_at, transaction_id, file_name, mime_type, size_bytes, storage_path)
      values (gen_random_uuid(), a, '0001', x, 'f.pdf', 'application/pdf', 1, b::text || '/robado');
    raise exception 'FALLO: adjunto con ruta de otro usuario' using errcode = 'P0001';
  exception when check_violation then null;
  end;

  -- Archivos: cada usuario solo ve los de su carpeta.
  insert into storage.objects (bucket_id, name) values
    ('receipts', a::text || '/' || x::text),
    ('receipts', b::text || '/otro');
  perform set_config('request.jwt.claims', claims_b, true);
  perform set_config('role', 'authenticated', true);
  select count(*) into n from storage.objects where bucket_id = 'receipts';
  if n <> 1 then raise exception 'FALLO: B ve % archivos de receipts', n; end if;
  update storage.objects set name = b::text || '/movido' where name = a::text || '/' || x::text;
  get diagnostics n = row_count;
  if n <> 0 then raise exception 'FALLO: B mueve archivos de A'; end if;
  begin
    insert into storage.objects (bucket_id, name) values ('receipts', a::text || '/intruso');
    raise exception 'FALLO: B escribe en la carpeta de A' using errcode = 'P0001';
  exception when insufficient_privilege then null;
  end;
  perform set_config('role', 'none', true);

  -- Reglas del dominio.
  begin
    insert into public.transactions (id, user_id, updated_at, amount, currency, occurred_on)
      values (gen_random_uuid(), a, '0001', -1, 'USD', '2026-01-01');
    raise exception 'FALLO: gasto negativo aceptado' using errcode = 'P0001';
  exception when check_violation then null;
  end;

  insert into public.transactions (id, user_id, updated_at, kind, amount, currency, occurred_on)
    values (gen_random_uuid(), a, '0001', 'adjustment', -1, 'USD', '2026-01-01');

  begin
    insert into public.accounts (id, user_id, updated_at, name, currency)
      values (gen_random_uuid(), a, '0001', 'c', 'usd');
    raise exception 'FALLO: moneda inválida aceptada' using errcode = 'P0001';
  exception when check_violation then null;
  end;

  -- Eliminar la cuenta: solo quien llama puede borrarse a sí mismo; no recibe parámetros
  -- (así A nunca puede pedir borrar a B) y borrar a A no toca nada de B.
  insert into public.profiles (id, user_id, updated_at) values (b, b, '0001');
  insert into public.accounts (id, user_id, updated_at, name, currency)
    values (gen_random_uuid(), b, '0001', 'Cuenta de B', 'USD');

  select count(*) into n
    from pg_proc p
    join pg_namespace ns on ns.oid = p.pronamespace
    where ns.nspname = 'public' and p.proname = 'delete_account' and p.pronargs <> 0;
  if n <> 0 then
    raise exception 'FALLO: delete_account no debe aceptar parámetros que permitan borrar a otro';
  end if;

  perform set_config('request.jwt.claims', '', true);
  perform set_config('role', 'anon', true);
  begin
    perform public.delete_account();
    raise exception 'FALLO: anon ejecuta delete_account' using errcode = 'P0001';
  exception when insufficient_privilege then null;
  end;

  perform set_config('request.jwt.claims', claims_a, true);
  perform set_config('role', 'authenticated', true);
  perform public.delete_account();
  perform set_config('role', 'none', true);
  perform set_config('request.jwt.claims', '', true);

  select count(*) into n from auth.users where id = a;
  if n <> 0 then raise exception 'FALLO: A sigue en auth.users tras delete_account'; end if;

  foreach t in array user_tables loop
    execute format('select count(*) from public.%I where user_id = $1', t) into n using a;
    if n <> 0 then raise exception 'FALLO: quedan datos de A en % tras eliminar la cuenta', t; end if;
  end loop;

  select count(*) into n from auth.users where id = b;
  if n <> 1 then raise exception 'FALLO: delete_account de A borró a B de auth.users'; end if;
  select count(*) into n from public.profiles where user_id = b;
  if n <> 1 then raise exception 'FALLO: delete_account de A borró el perfil de B'; end if;
  select count(*) into n from public.accounts where user_id = b;
  if n <> 1 then raise exception 'FALLO: delete_account de A borró las cuentas de B'; end if;
  select count(*) into n from public.assets where user_id = b;
  if n <> 1 then raise exception 'FALLO: delete_account de A borró los activos de B'; end if;
end;
$$;

-- Límite de 4000 caracteres en los textos de usuario (0005_limits.sql).
do $$
declare
  b constant uuid := '00000000-0000-4000-8000-00000000000b';
  n bigint;
begin
  select count(*) into n
  from information_schema.columns c
  where c.table_schema = 'public'
    and c.data_type = 'text'
    and exists (
      select 1 from information_schema.columns u
      where u.table_schema = 'public' and u.table_name = c.table_name
        and u.column_name = 'user_id'
    )
    and not exists (
      select 1 from pg_constraint k
      where k.conrelid = format('public.%I', c.table_name)::regclass
        and k.conname = c.table_name || '_' || c.column_name || '_len'
    );
  if n <> 0 then raise exception 'FALLO: % columnas de texto sin límite de longitud', n; end if;

  -- Cuenta caracteres, no bytes: "é" ocupa dos bytes. Cada cambio sube `updated_at`,
  -- porque `sync_guard` descarta los que no lo hacen.
  update public.accounts set note = repeat('é', 4000), updated_at = '9998' where user_id = b;
  get diagnostics n = row_count;
  if n <> 1 then raise exception 'FALLO: no se aceptó un texto de 4000 caracteres'; end if;
  begin
    update public.accounts set note = repeat('é', 4001), updated_at = '9999' where user_id = b;
    raise exception 'FALLO: se aceptó un texto de 4001 caracteres' using errcode = 'P0001';
  exception when check_violation then null;
  end;
end;
$$;

rollback;
