-- Costo cero: el plan gratuito de EODHD es de uso personal y no permite mostrar sus precios a
-- otras personas. Desde aquí, el worker solo pide a EODHD los activos del dueño del proyecto y
-- solo el dueño lee esos precios. Criptos (CoinGecko) y divisas siguen para todos; los demás
-- usuarios ponen un precio manual a sus acciones y ETF.
--
-- El dueño se registra una vez en el SQL Editor, escribiendo su propio correo:
--   insert into private.eodhd_owner (user_id)
--     select id from auth.users where email = 'tu-correo';
-- Sin esa fila nadie recibe precios de EODHD.

create table private.eodhd_owner (
  user_id uuid primary key references auth.users (id) on delete cascade
);
revoke all on private.eodhd_owner from public, anon, authenticated;

-- ¿El usuario de la sesión puede ver precios de EODHD? La usa la política de `asset_prices`:
-- `security definer` porque los usuarios no tienen acceso al esquema `private`.
create function public.sees_eodhd()
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
  select exists (
    select 1 from private.eodhd_owner o where o.user_id = (select auth.uid())
  )
$$;
revoke all on function public.sees_eodhd() from public, anon;
grant execute on function public.sees_eodhd() to authenticated, service_role;

drop policy asset_prices_select on public.asset_prices;
create policy asset_prices_select on public.asset_prices for select to authenticated
  using (provider <> 'eodhd' or (select public.sees_eodhd()));

-- Igual que en 0002, pero los símbolos de EODHD solo salen de los activos del dueño.
create or replace function public.held_symbols()
returns table (provider text, symbol text, currency text)
language sql
stable
security definer
set search_path = ''
as $$
  select distinct on (a.provider, upper(a.provider_symbol))
    a.provider, a.provider_symbol, a.currency::text
  from public.assets a
  where a.deleted_at is null
    and coalesce(a.provider_symbol, '') <> ''
    and (
      a.provider = 'coingecko'
      or (a.provider = 'eodhd'
        and exists (select 1 from private.eodhd_owner o where o.user_id = a.user_id))
    )
  order by a.provider, upper(a.provider_symbol), a.currency
$$;
