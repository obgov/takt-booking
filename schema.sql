create table if not exists people(phone text primary key, fullname text not null);
create table if not exists sessions(token uuid primary key default gen_random_uuid(), phone text references people, expires timestamptz default now()+interval '1 day');
create table if not exists calendars(id text primary key default gen_random_uuid()::text, owner text unique, title text not null, days text not null,a int not null,b int not null,cap int not null check(cap between 1 and 100));
insert into calendars(id,owner,title,days,a,b,cap) values('forma','demo','Студия Форма','123456',9,19,1) on conflict do nothing;
create table if not exists bookings(id uuid primary key default gen_random_uuid(),c text references calendars,t bigint,p text references people,unique(c,t,p));
create table if not exists events(id uuid primary key,payload jsonb,sent boolean default false);
create table if not exists received(id uuid primary key,payload jsonb);

alter table sessions add column if not exists account_role text not null default 'client' check(account_role in ('admin','client'));
alter table calendars add column if not exists schedule jsonb;
-- Import each old weekly template just once.
update calendars k set schedule=(
 select jsonb_object_agg(d,jsonb_build_object('a',k.a,'b',k.b,'cap',k.cap))
 from generate_series(0,6) d where position(d::text in k.days)>0
) where schedule is null;
alter table calendars alter column days drop not null, alter column a drop not null,
 alter column b drop not null, alter column cap drop not null;

create or replace function slot_capacity(plan jsonb,ms bigint) returns int language sql stable as $$
 select case when ms%3600000=0 and ms>extract(epoch from now())*1000 and ms<extract(epoch from now()+interval '28 days')*1000
 and extract(hour from dt)>=(rule->>'a')::int and extract(hour from dt)<(rule->>'b')::int
 then (rule->>'cap')::int else 0 end
 from (select to_timestamp(ms/1000) at time zone 'Europe/Moscow' dt) z
 cross join lateral (select plan->(extract(dow from dt)::int::text) as rule) q
$$;

create or replace function booking_api(x jsonb,s text) returns jsonb language plpgsql as $$
declare
 op text:=coalesce(x->>'op','');
 phone_no text;
 cal calendars%rowtype;
 mine text;
 sid uuid;
 selected bigint;
 bid uuid;
 nm text:=trim(x->>'name');
 account text;
 plan jsonb:=x->'schedule';
 rule record;
begin
 select phone,account_role into phone_no,account from sessions where token::text=s and expires>now();
 if op='login' then
  if x->>'code' is distinct from '0000' then raise exception 'Неверный код'; end if;
  phone_no:=regexp_replace(regexp_replace(x->>'phone','[^0-9]','','g'),'^8([0-9]{10})$','7\1');
  if coalesce(phone_no,'') !~ '^[0-9]{10,15}$' then raise exception 'Проверьте телефон'; end if;
  if not exists(select from people where phone=phone_no) then
   if coalesce(nm,'') !~ '^\S+\s+\S+' or length(nm)>80 then raise exception 'Укажите имя и фамилию'; end if;
   insert into people values(phone_no,nm) on conflict do nothing;
  end if;
  account:=coalesce(x->>'role','client');
  if account not in ('client','admin') then raise exception 'Неизвестная роль'; end if;
  delete from sessions where token::text=s;
  insert into sessions(phone,account_role) values(phone_no,account) returning token into sid;
 elsif op='logout' then
  delete from sessions where token::text=s;
  phone_no:=null;
  account:=null;
 elsif op in ('save','book','cancel') and phone_no is null then raise exception 'Войдите снова';
 end if;
 if op='save' then
  if account<>'admin' then raise exception 'Войдите как администратор'; end if;
  if jsonb_typeof(plan) is distinct from 'object' or plan='{}' or length(x->>'title')>80 then
   raise exception 'Выберите хотя бы один рабочий день и проверьте название';
  end if;
  for rule in select * from jsonb_each(plan) loop
   if (rule.key ~ '^[0-6]$' and jsonb_typeof(rule.value)='object'
       and (rule.value->>'a')::int>=0 and (rule.value->>'b')::int<=24
       and (rule.value->>'a')::int<(rule.value->>'b')::int
       and (rule.value->>'cap')::int between 1 and 100
       and rule.value=jsonb_build_object('a',(rule.value->>'a')::int,'b',(rule.value->>'b')::int,'cap',(rule.value->>'cap')::int)) is not true
   then raise exception 'Проверьте часы и количество мест'; end if;
  end loop;
  insert into calendars(owner,title,schedule) values(phone_no,coalesce(nullif(trim(x->>'title'),''),(select fullname from people where phone=phone_no)),plan)
  on conflict(owner) do update set title=excluded.title,schedule=excluded.schedule returning id into mine;
  if exists(select t from bookings where c=mine and t>extract(epoch from now())*1000 group by t having count(*)>slot_capacity(plan,t)) then
   raise exception 'Расписание конфликтует с существующими записями';
  end if;
 elsif op in ('book','cancel') and account<>'client' then raise exception 'Войдите как клиент';
 end if;
 if account='admin' then select id into mine from calendars where owner=phone_no; end if;
 if op='book' then
  select * into cal from calendars where id=x->>'c' for update;
 else
  select * into cal from calendars where id=case when account='admin' and (op='save' or x->>'c'='own') then coalesce(mine,'forma') else coalesce(nullif(x->>'c','own'),'forma') end;
 end if;
 if cal.id is null then raise exception 'Календарь не найден'; end if;
 if op='cancel' then delete from bookings where id::text=x->>'id' and p=phone_no and t>extract(epoch from now())*1000;
 elsif op='book' then
  selected:=(x->>'t')::bigint;
  if coalesce(slot_capacity(cal.schedule,selected),0)=0 then raise exception 'Время недоступно'; end if;
  if not exists(select from bookings where c=cal.id and t=selected and p=phone_no) then
   if (select count(*) from bookings where c=cal.id and t=selected)>=slot_capacity(cal.schedule,selected) then raise exception 'Место уже заняли'; end if;
   insert into bookings(c,t,p) values(cal.id,selected,phone_no) returning id into bid;
   insert into events(id,payload) values(bid,jsonb_build_object('id',bid,'type','booking.created','calendar',cal.id,'start',to_timestamp(selected/1000),'duration',60));
  end if;
 end if;
 return jsonb_build_object('token',sid,'name',(select fullname from people where phone=phone_no),'mine',mine,'c',jsonb_build_object('id',cal.id,'title',cal.title,'schedule',cal.schedule),'role',account,
 'visits',coalesce((select jsonb_agg(jsonb_build_object('id',r.id,'t',r.t,'name',p.fullname,'phone',p.phone) order by r.t,p.fullname)
 from bookings r join people p on p.phone=r.p where r.c=mine and r.t>extract(epoch from now())*1000),'[]'),
 'items',coalesce((select jsonb_agg(jsonb_build_object('id',r.id,'c',r.c,'t',r.t,'title',k.title) order by r.t) from bookings r join calendars k on k.id=r.c where account='client' and r.p=phone_no),'[]'),
 'slots',coalesce((select jsonb_agg(jsonb_build_array(ms,capacity-(select count(*) from bookings where c=cal.id and t=ms),capacity) order by ms)
 from generate_series(1,672) n cross join lateral (select (floor(extract(epoch from now())/3600)::bigint+n)*3600000 ms) z
 cross join lateral (select slot_capacity(cal.schedule,ms) capacity) q
 where capacity>0),'[]'));
end $$;
