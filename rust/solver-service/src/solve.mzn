enum Transport = {Public, Car1, Scooter0, Bike0};
enum BKind = {Slot, Staff};

array[int] of int: slots_service_user_id;
array[int] of int: slots_availability;
array[int] of int: slots_earliest_start;
array[int] of int: slots_latest_start;
array[int] of opt int: slots_ideal_start;
array[int] of opt int: slots_permissioned_from;
array[int] of opt int: slots_permissioned_to;
array[int] of int: slots_duration_mins;
array[int] of int: slots_max_late_mins;
array[int] of opt int: shifts_start_time;
array[int] of int: slots_weight;
array[int] of int: slots_max_early_leave_min;
array[int] of int: slots_staffs_early_leave_count;
array[int] of opt int: slots_gender;
array[int] of opt int: shifts_staff1_id;
array[int] of opt int: shifts_staff2_id;
array[int] of int: slots_staffs_required;

array[int] of int: staffs_postcode;
array[int] of opt int: staffs_gender;
array[int] of int: staffs_transport;
array[int] of opt int: staffs_break_mins;
array[int] of opt int: staffs_break_required_after_mins;
array[int] of int: staffs_availability;
array[int] of opt int: staffs_last_night_postcode;
array[int] of opt int: staffs_last_night_end;
array[int] of opt int: staffs_last_night_mins;

array[int] of int: service_users_postcode;
array[int] of opt int: service_users_distinct_staff_per_day;
array[int] of opt int: service_users_staff_call_per_day;

array[int] of int: whitelists_staff_id;
array[int] of int: whitelists_b_id;
array[int] of int: whitelists_b_kind;
array[int] of int: holidays_staff_id;
array[int] of int: holidays_availability;
array[int] of int: holidays_is_on;

array[int] of int: travels_from;
array[int] of int: travels_to;
array[int] of int: travels_transport;
array[int] of int: travels_travel_mins;
array[int] of opt int: travels_departure_time;

int: weight_min_same_client_gap_mins;
int: weight_penalty_partial_double_up;
int: weight_penalty_per_minute_early_leave;
int: weight_penalty_per_minute_late;
int: weight_penalty_per_minute_permissioned_stretch;
int: weight_penalty_per_minute_start_moved;
int: weight_penalty_per_minute_travel;
int: weight_penalty_per_taxi_journey;
int: weight_penalty_uncovered_visit;

set of int: SLOT = index_set(slots_service_user_id);
set of int: STAFF = index_set(staffs_postcode);
set of int: SERVICE_USER = index_set(service_users_postcode);
set of int: TRAVEL = index_set(travels_from);
int: DAY = 24 * 60;
int: REST_MINS = 11 * 60;
int: MAX_WORK_MINS = 13 * 60;
set of int: POSTCODE = 1..max([staffs_postcode[t] | t in STAFF] ++ [service_users_postcode[u] | u in SERVICE_USER]);

set of int: DIRECT = {r | r in TRAVEL where absent(travels_departure_time[r])};
set of int: TRANSIT = {r | r in TRAVEL where occurs(travels_departure_time[r])};
array[POSTCODE, POSTCODE, Transport] of opt int: direct_mins = array3d(POSTCODE, POSTCODE, Transport, [
    let { set of int: rows = {r | r in DIRECT where travels_from[r] = pa /\ travels_to[r] = pb /\ to_enum(Transport, travels_transport[r]) = tr} } in
    if pa = pb then 0 elseif rows = {} then <> else min([travels_travel_mins[r] | r in rows]) endif
    | pa, pb in POSTCODE, tr in Transport]);
array[POSTCODE, POSTCODE] of set of int: transit_rows = array2d(POSTCODE, POSTCODE, [
    {r | r in TRANSIT where travels_from[r] = pa /\ travels_to[r] = pb} | pa, pb in POSTCODE]);

function int: client_postcode(int: s) = service_users_postcode[slots_service_user_id[s]];
function int: window_from(int: s) = if occurs(slots_permissioned_from[s]) then deopt(slots_permissioned_from[s]) else slots_earliest_start[s] endif;
function int: window_to(int: s) = if occurs(slots_permissioned_to[s]) then deopt(slots_permissioned_to[s]) else slots_latest_start[s] endif;
function int: seats(Transport: tr) = if tr = Car1 then 1 else 0 endif;
function bool: whitelisted(int: s, int: t) = exists(w in index_set(whitelists_staff_id))(to_enum(BKind, whitelists_b_kind[w]) = Slot /\ whitelists_b_id[w] = s /\ whitelists_staff_id[w] = t);
function bool: whitelisted_with(int: t1, int: t2) = exists(w in index_set(whitelists_staff_id))(to_enum(BKind, whitelists_b_kind[w]) = Staff /\ ((whitelists_staff_id[w] = t1 /\ whitelists_b_id[w] = t2) \/ (whitelists_staff_id[w] = t2 /\ whitelists_b_id[w] = t1)));
function bool: on_holiday(int: s, int: t) = exists(h in index_set(holidays_staff_id))(holidays_staff_id[h] = t /\ holidays_is_on[h] = 1 /\ holidays_availability[h] = slots_availability[s]);
function bool: gender_ok(int: s, int: t) =
    if absent(slots_gender[s]) then true elseif absent(staffs_gender[t]) then true else deopt(staffs_gender[t]) = deopt(slots_gender[s]) endif;
function bool: available(int: t, int: av) = (staffs_availability[t] div pow(2, av - 1)) mod 2 = 1;
function bool: allowed(int: s, int: t) = whitelisted(s, t) /\ available(t, slots_availability[s]) /\ not on_holiday(s, t) /\ gender_ok(s, t);
function int: start_postcode(int: t) = if occurs(staffs_last_night_postcode[t]) then deopt(staffs_last_night_postcode[t]) else staffs_postcode[t] endif;
function bool: pinned_to(opt int: staff_id, int: t) = if occurs(staff_id) then deopt(staff_id) = t else false endif;
function bool: pinned(int: s, int: t) = pinned_to(shifts_staff1_id[s], t) \/ pinned_to(shifts_staff2_id[s], t);
function bool: can_follow(int: a, int: b) =
    a != b /\ window_from(a) + slots_duration_mins[a] - slots_max_early_leave_min[a] <= window_to(b) + slots_max_late_mins[b];
function bool: leg_possible(int: a, int: b, int: t) = can_follow(a, b) /\ allowed(a, t) /\ allowed(b, t);
function bool: ride_possible(int: a, int: b, int: r, int: d) =
    r != d /\ seats(to_enum(Transport, staffs_transport[d])) > 0 /\ seats(to_enum(Transport, staffs_transport[r])) = 0 /\ slots_staffs_required[a] >= 2 /\
    leg_possible(a, b, r) /\ leg_possible(a, b, d) /\ occurs(direct_mins[client_postcode(a), client_postcode(b), Car1]);

array[SLOT, STAFF] of var bool: covered;
array[SLOT] of var 0..DAY - 1: start_time;
array[SLOT] of var 0..max([slots_staffs_required[s] | s in SLOT]): uncovered;
array[SLOT, STAFF] of var 0..max([slots_max_late_mins[s] | s in SLOT]): late_mins;
array[SLOT, STAFF] of var 0..max([slots_max_early_leave_min[s] | s in SLOT]): early_leave_min;
array[SLOT, STAFF] of var bool: taxi_journey;
array[SLOT, STAFF] of var bool: first_shift :: no_output;
array[SLOT, SLOT, STAFF] of var bool: after :: no_output;
array[SLOT, SLOT, STAFF] of var bool: pool :: no_output;
array[SLOT, SLOT, STAFF, STAFF] of var bool: ride :: no_output;
array[SLOT, SLOT, STAFF] of var 0..2 * DAY: arrival :: no_output;
array[SLOT, SLOT, STAFF] of var 0..DAY: leg_mins :: no_output;
array[SLOT, SLOT, STAFF] of var 0..DAY: ride_mins :: no_output;
array[SLOT, STAFF] of var 0..DAY: home_mins :: no_output;
array[SLOT, STAFF] of var 0..DAY: stretch_start :: no_output;
array[SLOT, STAFF] of var 0..MAX_WORK_MINS: worked :: no_output;
var int: penalty;

predicate leg(int: pa, int: pb, Transport: tr, var int: depart, var int: arrive, var bool: taxi, var bool: pooled, var int: riding) =
    if pa = pb then arrive = depart /\ not taxi /\ not pooled /\ riding = 0
    else let {
        opt int: own = direct_mins[pa, pb, tr];
        opt int: cab = direct_mins[pa, pb, Car1];
        set of int: rows = if tr = Public then transit_rows[pa, pb] else {} endif;
        int: n = card(rows);
        array[0..n] of int: departure_time = array1d(0..n, [0] ++ [deopt(travels_departure_time[r]) | r in rows]);
        array[0..n] of int: travel_mins = array1d(0..n, [0] ++ [travels_travel_mins[r] | r in rows]);
        var 0..n: k;
        var bool: own_used;
    } in
        (if occurs(cab) then (taxi -> (arrive = depart + deopt(cab) /\ riding = deopt(cab))) /\ (pooled -> (arrive = depart + deopt(cab) /\ riding = deopt(cab))) else not taxi /\ not pooled endif) /\
        (if occurs(own) then (own_used -> (arrive = depart + deopt(own) /\ riding = deopt(own))) else not own_used endif) /\
        (k > 0 -> (departure_time[k] >= depart /\ arrive = departure_time[k] + travel_mins[k] /\ riding = travel_mins[k])) /\
        (bool2int(taxi) + bool2int(own_used) + bool2int(k > 0) + bool2int(pooled) = 1)
    endif;

predicate home_leg(int: ph, int: pb, Transport: tr, var int: arrive_by, var int: mins, var bool: taxi) =
    if ph = pb then mins = 0 /\ not taxi
    else let {
        opt int: own = direct_mins[ph, pb, tr];
        opt int: cab = direct_mins[ph, pb, Car1];
        set of int: rows = if tr = Public then transit_rows[ph, pb] else {} endif;
        int: n = card(rows);
        array[0..n] of int: departure_time = array1d(0..n, [0] ++ [deopt(travels_departure_time[r]) | r in rows]);
        array[0..n] of int: travel_mins = array1d(0..n, [0] ++ [travels_travel_mins[r] | r in rows]);
        var 0..n: k;
        var bool: own_used;
    } in
        (if occurs(cab) then (taxi -> mins = deopt(cab)) else not taxi endif) /\
        (if occurs(own) then (own_used -> mins = deopt(own)) else not own_used endif) /\
        (k > 0 -> (departure_time[k] + travel_mins[k] <= arrive_by /\ mins = travel_mins[k])) /\
        (bool2int(taxi) + bool2int(own_used) + bool2int(k > 0) = 1)
    endif;

constraint forall(s in SLOT)(start_time[s] >= window_from(s) /\ start_time[s] <= window_to(s));
constraint forall(s in SLOT where occurs(shifts_start_time[s]))(start_time[s] = deopt(shifts_start_time[s]));
constraint forall(s in SLOT)(sum(t in STAFF)(covered[s, t]) + uncovered[s] = slots_staffs_required[s]);
constraint forall(s in SLOT, t in STAFF where not allowed(s, t))(not covered[s, t]);
constraint forall(s in SLOT, t in STAFF where pinned(s, t))(covered[s, t]);
constraint forall(s in SLOT, t1, t2 in STAFF where slots_staffs_required[s] >= 2 /\ t1 < t2 /\ not whitelisted_with(t1, t2))(bool2int(covered[s, t1]) + bool2int(covered[s, t2]) <= 1);

constraint forall(s in SLOT, t in STAFF)(
    late_mins[s, t] <= slots_max_late_mins[s] /\
    early_leave_min[s, t] <= slots_max_early_leave_min[s] /\
    (not covered[s, t] -> (late_mins[s, t] = 0 /\ early_leave_min[s, t] = 0 /\ not taxi_journey[s, t] /\ not first_shift[s, t])));
constraint forall(s in SLOT)(sum(t in STAFF)(bool2int(early_leave_min[s, t] > 0)) <= slots_staffs_early_leave_count[s]);
constraint forall(s in SLOT, t in STAFF where seats(to_enum(Transport, staffs_transport[t])) > 0)(not taxi_journey[s, t]);

constraint forall(t in STAFF, s in SLOT)(sum(a in SLOT where a != s)(bool2int(after[a, s, t])) + bool2int(first_shift[s, t]) = bool2int(covered[s, t]));
constraint forall(t in STAFF, s in SLOT)(sum(b in SLOT where b != s)(bool2int(after[s, b, t])) <= bool2int(covered[s, t]));
constraint forall(t in STAFF)(sum(s in SLOT)(bool2int(first_shift[s, t])) <= 1);
constraint forall(t in STAFF, s in SLOT)(not after[s, s, t] /\ not pool[s, s, t] /\ arrival[s, s, t] = 0 /\ leg_mins[s, s, t] = 0 /\ ride_mins[s, s, t] = 0);
constraint forall(a, b in SLOT, t in STAFF where a != b /\ not leg_possible(a, b, t))(
    not after[a, b, t] /\ not pool[a, b, t] /\ arrival[a, b, t] = 0 /\ leg_mins[a, b, t] = 0 /\ ride_mins[a, b, t] = 0);

constraint forall(a, b in SLOT, t in STAFF where leg_possible(a, b, t))(
    let { var int: depart = start_time[a] + slots_duration_mins[a] - early_leave_min[a, t] } in
    (after[a, b, t] -> (
        start_time[b] >= depart /\
        arrival[a, b, t] <= start_time[b] + late_mins[b, t] /\
        leg_mins[a, b, t] = arrival[a, b, t] - depart /\
        leg(client_postcode(a), client_postcode(b), to_enum(Transport, staffs_transport[t]), depart, arrival[a, b, t], taxi_journey[b, t], pool[a, b, t], ride_mins[a, b, t]))) /\
    (not after[a, b, t] -> (leg_mins[a, b, t] = 0 /\ arrival[a, b, t] = 0 /\ ride_mins[a, b, t] = 0 /\ not pool[a, b, t])));

constraint forall(a, b in SLOT, r, d in STAFF where not ride_possible(a, b, r, d))(not ride[a, b, r, d]);
constraint forall(a, b in SLOT, r, d in STAFF where ride_possible(a, b, r, d))(
    ride[a, b, r, d] -> (after[a, b, r] /\ after[a, b, d] /\ pool[a, b, r] /\ arrival[a, b, r] = arrival[a, b, d]));
constraint forall(a, b in SLOT, r in STAFF where a != b)(pool[a, b, r] -> sum(d in STAFF)(bool2int(ride[a, b, r, d])) >= 1);
constraint forall(a, b in SLOT, d in STAFF where a != b /\ seats(to_enum(Transport, staffs_transport[d])) > 0)(sum(r in STAFF)(bool2int(ride[a, b, r, d])) <= seats(to_enum(Transport, staffs_transport[d])));

constraint forall(s in SLOT, t in STAFF where allowed(s, t))(
    (first_shift[s, t] -> home_leg(start_postcode(t), client_postcode(s), to_enum(Transport, staffs_transport[t]), start_time[s] + late_mins[s, t], home_mins[s, t], taxi_journey[s, t])) /\
    (not first_shift[s, t] -> home_mins[s, t] = 0));
constraint forall(s in SLOT, t in STAFF where not allowed(s, t))(home_mins[s, t] = 0);

constraint forall(u in SERVICE_USER)(
    let { array[int] of int: order = sort_by([s | s in SLOT where slots_service_user_id[s] = u], [slots_earliest_start[s] | s in SLOT where slots_service_user_id[s] = u]) } in
    forall(i in 1..length(order) - 1)(
        start_time[order[i + 1]] - start_time[order[i]] >= min(weight_min_same_client_gap_mins, slots_earliest_start[order[i + 1]] - slots_earliest_start[order[i]])) /\
    (if occurs(service_users_staff_call_per_day[u]) then
        forall(t in STAFF)(sum(s in SLOT where slots_service_user_id[s] = u)(bool2int(covered[s, t])) <= deopt(service_users_staff_call_per_day[u])) else true endif) /\
    (if occurs(service_users_distinct_staff_per_day[u]) then
        sum(t in STAFF)(bool2int(exists(s in SLOT where slots_service_user_id[s] = u)(covered[s, t]))) <= deopt(service_users_distinct_staff_per_day[u]) else true endif));

constraint forall(t in STAFF, s in SLOT)(first_shift[s, t] -> stretch_start[s, t] = start_time[s]);
constraint forall(t in STAFF where occurs(staffs_break_mins[t]) /\ occurs(staffs_break_required_after_mins[t]), a, b in SLOT where leg_possible(a, b, t))(
    let { var bool: rested = start_time[b] - (start_time[a] + slots_duration_mins[a] - early_leave_min[a, t]) - ride_mins[a, b, t] >= deopt(staffs_break_mins[t]) } in
    (after[a, b, t] /\ rested -> stretch_start[b, t] = start_time[b]) /\
    (after[a, b, t] /\ not rested -> (
        stretch_start[b, t] = stretch_start[a, t] /\
        start_time[b] + slots_duration_mins[b] <= stretch_start[a, t] + deopt(staffs_break_required_after_mins[t]))));

function bool: night(int: s) = (slots_availability[s] - 1) mod 5 = 4;
constraint forall(n, s in SLOT, t in STAFF where night(n) /\ s != n /\ allowed(n, t) /\ allowed(s, t))(
    (covered[n, t] /\ covered[s, t]) -> start_time[s] + slots_duration_mins[s] - early_leave_min[s, t] + REST_MINS <= start_time[n]);

constraint forall(s in SLOT, t in STAFF)(not covered[s, t] -> worked[s, t] = 0);
constraint forall(s in SLOT, t in STAFF)(first_shift[s, t] ->
    if occurs(staffs_last_night_end[t]) then
        start_time[s] + late_mins[s, t] >= deopt(staffs_last_night_end[t]) + home_mins[s, t] /\
        worked[s, t] = slots_duration_mins[s] - early_leave_min[s, t] + bool2int(start_time[s] - deopt(staffs_last_night_end[t]) < REST_MINS) * deopt(staffs_last_night_mins[t])
    else worked[s, t] = slots_duration_mins[s] - early_leave_min[s, t] endif);
constraint forall(a, b in SLOT, t in STAFF where leg_possible(a, b, t))(
    let { var bool: rested = start_time[b] - (start_time[a] + slots_duration_mins[a] - early_leave_min[a, t]) >= REST_MINS } in
    (after[a, b, t] /\ rested -> worked[b, t] = slots_duration_mins[b] - early_leave_min[b, t]) /\
    (after[a, b, t] /\ not rested -> worked[b, t] = worked[a, t] + slots_duration_mins[b] - early_leave_min[b, t]));

constraint penalty =
    sum(s in SLOT)(weight_penalty_uncovered_visit * slots_weight[s] * uncovered[s]) +
    sum(s in SLOT where slots_staffs_required[s] >= 2)(weight_penalty_partial_double_up * bool2int(uncovered[s] > 0 /\ uncovered[s] < slots_staffs_required[s])) +
    sum(s in SLOT)(weight_penalty_per_minute_permissioned_stretch * max(0, max(slots_earliest_start[s] - start_time[s], start_time[s] - slots_latest_start[s]))) +
    sum(s in SLOT where occurs(slots_ideal_start[s]))(weight_penalty_per_minute_start_moved * abs(start_time[s] - deopt(slots_ideal_start[s]))) +
    sum(s in SLOT, t in STAFF)(
        weight_penalty_per_minute_late * late_mins[s, t] +
        weight_penalty_per_minute_early_leave * early_leave_min[s, t] +
        weight_penalty_per_taxi_journey * bool2int(taxi_journey[s, t])) +
    weight_penalty_per_minute_travel * (sum(a, b in SLOT, t in STAFF)(leg_mins[a, b, t]) + sum(s in SLOT, t in STAFF)(home_mins[s, t]));

solve minimize penalty;

output ["\(fix(penalty))" ++ concat([" \(s) \(t) \(fix(start_time[s]))" | s in SLOT, t in STAFF where fix(covered[s, t])])];
