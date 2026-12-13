-- Límite de longitud para todo texto que escribe un usuario (hallazgo 1 de la auditoría F10-C01):
-- sin él, alguien podría llenar la cuota de la base con textos enormes.
-- La app recorta los textos al mismo límite antes de guardar (`caudal_sync::MAX_TEXT_CHARS`), así
-- que nunca envía una fila que el servidor rechace.
-- Cubre las columnas de texto de todas las tablas con `user_id`. Una tabla nueva debe añadir los
-- suyos en su migración: `supabase/tests/rls.sql` falla si falta alguno.

do $$
declare
  col record;
begin
  for col in
    select c.table_name, c.column_name
    from information_schema.columns c
    where c.table_schema = 'public'
      and c.data_type = 'text'
      and exists (
        select 1 from information_schema.columns u
        where u.table_schema = 'public' and u.table_name = c.table_name
          and u.column_name = 'user_id'
      )
  loop
    execute format(
      'alter table public.%I add constraint %I check (char_length(%I) <= 4000)',
      col.table_name, col.table_name || '_' || col.column_name || '_len', col.column_name
    );
  end loop;
end;
$$;
