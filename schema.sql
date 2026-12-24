create table if not exists people(phone text primary key, fullname text not null);
create table if not exists sessions(token uuid primary key default gen_random_uuid(), phone text references people, expires timestamptz default now()+interval '1 day');
create table if not exists calendars(id text primary key default gen_random_uuid()::text, owner text unique, title text not null, days text not null,a int not null,b int not null,cap int not null check(cap between 1 and 100));
insert into calendars values('forma','demo','Студия Форма','123456',9,19,1) on conflict do nothing;
create table if not exists bookings(id uuid primary key default gen_random_uuid(),c text references calendars,t bigint,p text references people,unique(c,t,p));
create table if not exists events(id uuid primary key,payload jsonb,sent boolean default false);
create table if not exists received(id uuid primary key,payload jsonb);

create or replace function available(d text,a int,b int,t bigint) returns boolean language sql stable as $$
 select t%3600000=0 and t>extract(epoch from now())*1000 and t<extract(epoch from now()+interval '28 days')*1000
 and position(extract(dow from dt)::int::text in d)>0 and extract(hour from dt)>=a and extract(hour from dt)<b
 from (select to_timestamp(t/1000) at time zone 'Europe/Moscow' dt) z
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
 wd text:=x->>'days';
 start_h int:=(x->>'a')::int;
 end_h int:=(x->>'b')::int;
 lim int:=(x->>'cap')::int;
begin
 select phone into phone_no from sessions where token::text=s and expires>now();
 if op='login' then
  if x->>'code' is distinct from '0000' then raise exception 'Неверный код'; end if;
  phone_no:=regexp_replace(regexp_replace(x->>'phone','[^0-9]','','g'),'^8([0-9]{10})$','7\1');
  if coalesce(phone_no,'') !~ '^[0-9]{10,15}$' then raise exception 'Проверьте телефон'; end if;
  if not exists(select from people where phone=phone_no) then
   if coalesce(nm,'') !~ '^\S+\s+\S+' or length(nm)>80 then raise exception 'Укажите имя и фамилию'; end if;
   insert into people values(phone_no,nm) on conflict do nothing;
  end if;
  insert into sessions(phone) values(phone_no) returning token into sid;
 elsif op='logout' then
  delete from sessions where token::text=s;
  phone_no:=null;
 elsif op in ('save','book','cancel') and phone_no is null then raise exception 'Войдите снова';
 end if;
 if op='save' then
  if (wd ~ '^[0-6]{1,7}$' and start_h>=0 and end_h<=24 and end_h>start_h and lim between 1 and 100 and length(coalesce(x->>'title',''))<=80) is not true then raise exception 'Проверьте дни и часы'; end if;
  select id into mine from calendars where owner=phone_no for update;
  if exists(select t from bookings where c=mine and t>extract(epoch from now())*1000 group by t having count(*)>lim or not available(wd,start_h,end_h,t)) then raise exception 'Расписание конфликтует с записями'; end if;
  insert into calendars(owner,title,days,a,b,cap) values(phone_no,coalesce(nullif(trim(x->>'title'),''),(select fullname from people where phone=phone_no)),wd,start_h,end_h,lim)
  on conflict(owner) do update set title=excluded.title,days=wd,a=start_h,b=end_h,cap=lim;
 end if;
 select id into mine from calendars where owner=phone_no;
 if op='book' then
  select * into cal from calendars where id=x->>'c' for update;
 else
  select * into cal from calendars where id=case when op='save' then mine else coalesce(x->>'c','forma') end;
 end if;
 if cal.id is null then raise exception 'Календарь не найден'; end if;
 if op='cancel' then delete from bookings where id::text=x->>'id' and p=phone_no;
 elsif op='book' then
  selected:=(x->>'t')::bigint;
  if available(cal.days,cal.a,cal.b,selected) is not true then raise exception 'Время недоступно'; end if;
  if not exists(select from bookings where c=cal.id and t=selected and p=phone_no) then
   if (select count(*) from bookings where c=cal.id and t=selected)>=cal.cap then raise exception 'Место уже заняли'; end if;
   insert into bookings(c,t,p) values(cal.id,selected,phone_no) returning id into bid;
   insert into events(id,payload) values(bid,jsonb_build_object('id',bid,'type','booking.created','calendar',cal.id,'start',to_timestamp(selected/1000),'duration',60));
  end if;
 end if;
 return jsonb_build_object('token',sid,'name',(select fullname from people where phone=phone_no),'mine',mine,'c',to_jsonb(cal)-'owner',
 'items',coalesce((select jsonb_agg(jsonb_build_object('id',r.id,'c',r.c,'t',r.t,'title',k.title) order by r.t) from bookings r join calendars k on k.id=r.c where r.p=phone_no),'[]'),
 'slots',coalesce((select jsonb_agg(jsonb_build_array(ms,cal.cap-(select count(*) from bookings where c=cal.id and t=ms)) order by ms)
 from generate_series(1,672) n cross join lateral (select (floor(extract(epoch from now())/3600)::bigint+n)*3600000 ms) z
 where available(cal.days,cal.a,cal.b,ms)),'[]'));
end $$;
