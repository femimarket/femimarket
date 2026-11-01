% The solver written from rules.txt. Every constraint below is one line of its Rules section; the facts come from reader.py.

int: n_staff;
int: n_users;
int: n_calls;
set of int: STAFF = 1..n_staff;
set of int: USER = 1..n_users;
set of int: CALL = 1..n_calls;
set of int: PLACE = 1..n_staff + n_users;
set of int: PART = 1..5;
int: NIGHT = 5;
int: DAY = 24 * 60;
int: PUBLIC_TRANSPORT = 1;
int: CAR = 2;
int: SCOOTER = 3;
int: BIKE = 4;

array[CALL] of int: call_user;
array[CALL] of opt PART: call_part;
array[CALL] of int: call_earliest;
array[CALL] of int: call_latest;
array[CALL] of int: call_length;
array[CALL] of int: call_carers;
array[CALL] of opt int: call_ideal;
array[CALL] of opt int: call_from;
array[CALL] of opt int: call_to;
array[CALL] of int: call_weight;
array[CALL] of int: call_late;
array[CALL] of int: call_early;
array[CALL] of int: call_early_carers;
array[CALL] of opt int: call_gender;
array[CALL] of bool: call_block;
array[CALL] of opt int: call_fixed_start;
array[CALL, STAFF] of bool: fixed_to;
array[USER, STAFF] of bool: permitted_user;
array[CALL, STAFF] of bool: permitted_call;
array[STAFF] of int: staff_gender;
array[STAFF] of int: staff_transport;
array[STAFF] of int: staff_avoid_minutes;
array[STAFF] of int: staff_avoid_travel;
array[STAFF] of int: staff_travel_at_most;
array[STAFF] of opt int: staff_break;
array[STAFF] of opt int: staff_stretch;
array[STAFF, PART] of bool: staff_part;
array[STAFF, STAFF] of bool: works_with;
array[STAFF] of opt int: night_place;
array[STAFF] of opt int: night_end;
array[STAFF] of opt int: night_length;
array[USER] of opt int: user_distinct;
array[USER] of opt int: user_per_carer;
array[USER] of opt int: user_hours_from;
array[USER] of opt int: user_hours_to;
array[USER] of opt int: user_cover;
array[USER] of opt int: user_last_from;
array[USER] of opt int: user_last_to;
array[PLACE, PLACE] of opt int: car_mins;
array[PLACE, PLACE] of opt int: bike_mins;
array[PLACE, PLACE] of opt int: walk_mins;
array[PLACE, PLACE] of opt int: public_mins;
int: cost_missing;
opt int: cost_partial;
int: cost_outside;
opt int: cost_ideal;
int: cost_late;
opt int: cost_early;
int: cost_travel;
opt int: cost_taxi;
bool: rule_pairs;
bool: rule_lift;
bool: rule_break;
opt int: gap_same_user;
opt int: night_rest_hours;
opt int: stretch_hours;
opt int: rest_hours;
int: NIGHT_REST = if occurs(night_rest_hours) then deopt(night_rest_hours) * 60 else 0 endif;
int: STRETCH = if occurs(stretch_hours) then deopt(stretch_hours) * 60 else DAY endif;
int: REST = if occurs(rest_hours) then deopt(rest_hours) * 60 else 0 endif;
function int: cost(opt int: c) = if occurs(c) then deopt(c) else 0 endif;

function int: place(int: c) = n_staff + call_user[c];
% First call: the day starts at home, or where the night call was
function int: start_place(int: t) = if occurs(night_place[t]) then deopt(night_place[t]) else t endif;
function bool: driver(int: t) = staff_transport[t] = CAR;
% Travel: own transport; on public transport walking when quicker; a scooter as long as a car
function opt int: quicker(opt int: a, opt int: b) = if absent(a) then b elseif absent(b) then a else min(deopt(a), deopt(b)) endif;
function opt int: own_mins(int: pa, int: pb, int: t) =
    if pa = pb then 0
    elseif staff_transport[t] = CAR then car_mins[pa, pb]
    elseif staff_transport[t] = SCOOTER then car_mins[pa, pb]
    elseif staff_transport[t] = BIKE then bike_mins[pa, pb]
    else quicker(walk_mins[pa, pb], public_mins[pa, pb]) endif;
% Taxi: as long as a car
function opt int: taxi_mins(int: pa, int: pb) = if pa = pb then 0 else car_mins[pa, pb] endif;
% Permission
function bool: allowed(int: c, int: t) =
    (permitted_call[c, t] \/ permitted_user[call_user[c], t]) /\
    (if call_block[c] then exists(p in PART)(staff_part[t, p]) else staff_part[t, deopt(call_part[c])] endif) /\
    (absent(call_gender[c]) \/ staff_gender[t] = deopt(call_gender[c]));
% Start: the window
function int: window_from(int: c) = if occurs(call_from[c]) then deopt(call_from[c]) else call_earliest[c] endif;
function int: window_to(int: c) = if occurs(call_to[c]) then deopt(call_to[c]) else call_latest[c] endif;
function bool: can_follow(int: a, int: b) = a != b /\ window_from(a) + call_length[a] - call_early[a] <= window_to(b) + call_late[b];
function bool: leg_possible(int: a, int: b, int: t) = can_follow(a, b) /\ allowed(a, t) /\ allowed(b, t);
% Lift: a driver, a colleague without a car, two calls they both do, a road between them
function bool: ride_possible(int: a, int: b, int: r, int: d) =
    r != d /\ driver(d) /\ not driver(r) /\ leg_possible(a, b, r) /\ leg_possible(a, b, d) /\ occurs(taxi_mins(place(a), place(b)));

array[CALL, STAFF] of var bool: covered;
array[CALL] of var 0..DAY - 1: start_time;
array[CALL] of var 0..DAY: minutes;
array[CALL] of var 0..max(call_carers): uncovered;
array[CALL, STAFF] of var 0..max(call_late): late_mins;
array[CALL, STAFF] of var 0..max(call_early): early_leave_min;
array[CALL, STAFF] of var bool: taxi_journey;
array[CALL, STAFF] of var bool: first_shift :: no_output;
array[CALL, CALL, STAFF] of var bool: after :: no_output;
array[CALL, CALL, STAFF] of var bool: own_used :: no_output;
array[CALL, CALL, STAFF] of var bool: lift :: no_output;
array[CALL, CALL, STAFF, STAFF] of var bool: ride :: no_output;
array[CALL, CALL, STAFF] of var 0..DAY: leg_mins :: no_output;
array[CALL, STAFF] of var bool: home_own :: no_output;
array[CALL, STAFF] of var 0..DAY: home_mins :: no_output;
array[CALL, STAFF] of var 0..DAY: stretch_start :: no_output;
array[CALL, STAFF] of var 0..STRETCH: worked :: no_output;
var int: penalty;

% Cover
constraint forall(c in CALL where not call_block[c])(sum(t in STAFF)(bool2int(covered[c, t])) + uncovered[c] = call_carers[c]);
constraint forall(c in CALL where not call_block[c])(minutes[c] = call_length[c]);
% Hours: every visit to the service user starts no earlier than the first time and ends no later than the second
constraint forall(c in CALL where occurs(user_hours_from[call_user[c]]))(
    start_time[c] >= deopt(user_hours_from[call_user[c]]) /\ start_time[c] + minutes[c] <= deopt(user_hours_to[call_user[c]]));
% Cover in blocks: a block has one carer while it has minutes; a user's blocks add up to their cover, used ones first and in order, the last ending in its window
constraint forall(c in CALL where call_block[c])(uncovered[c] = 0 /\ minutes[c] <= deopt(user_cover[call_user[c]]) /\ sum(t in STAFF)(bool2int(covered[c, t])) = bool2int(minutes[c] > 0));
constraint forall(u in USER where occurs(user_cover[u]))(
    let { array[int] of int: blocks = [c | c in CALL where call_user[c] = u /\ call_block[c]] } in
    sum(i in 1..length(blocks))(minutes[blocks[i]]) = deopt(user_cover[u]) /\
    forall(i in 1..length(blocks) - 1)(start_time[blocks[i + 1]] >= start_time[blocks[i]] + minutes[blocks[i]] /\ (minutes[blocks[i + 1]] > 0 -> minutes[blocks[i]] > 0)) /\
    forall(i in 1..length(blocks))((minutes[blocks[i]] > 0 /\ (i = length(blocks) \/ minutes[blocks[min(i + 1, length(blocks))]] = 0)) ->
        (start_time[blocks[i]] + minutes[blocks[i]] >= deopt(user_last_from[u]) /\ start_time[blocks[i]] + minutes[blocks[i]] <= deopt(user_last_to[u]))));
% Permission
constraint forall(c in CALL, t in STAFF where not allowed(c, t))(not covered[c, t]);
% Fixed
constraint forall(c in CALL where occurs(call_fixed_start[c]))(start_time[c] = deopt(call_fixed_start[c]));
constraint forall(c in CALL, t in STAFF where fixed_to[c, t])(covered[c, t]);
% Pairs
constraint forall(c in CALL, t1, t2 in STAFF where rule_pairs /\ t1 < t2 /\ not (works_with[t1, t2] \/ works_with[t2, t1]))(not (covered[c, t1] /\ covered[c, t2]));
% Start
constraint forall(c in CALL)(start_time[c] >= window_from(c) /\ start_time[c] <= window_to(c));
% Lateness, Leaving early
constraint forall(c in CALL, t in STAFF)(late_mins[c, t] <= call_late[c] /\ early_leave_min[c, t] <= call_early[c]);
constraint forall(c in CALL, t in STAFF)(not covered[c, t] -> (late_mins[c, t] = 0 /\ early_leave_min[c, t] = 0 /\ not taxi_journey[c, t] /\ not first_shift[c, t]));
constraint forall(c in CALL)(sum(t in STAFF)(bool2int(early_leave_min[c, t] > 0)) <= call_early_carers[c]);
% Taxi: never a driver, and never without the rule; Lift: never without the rule
constraint forall(c in CALL, t in STAFF where driver(t) \/ absent(cost_taxi))(not taxi_journey[c, t]);
constraint forall(a, b in CALL, t in STAFF where not rule_lift)(not lift[a, b, t]);
% A carer's calls are one chain from the first
constraint forall(t in STAFF, c in CALL)(sum(a in CALL where a != c)(bool2int(after[a, c, t])) + bool2int(first_shift[c, t]) = bool2int(covered[c, t]));
constraint forall(t in STAFF, c in CALL)(sum(b in CALL where b != c)(bool2int(after[c, b, t])) <= bool2int(covered[c, t]));
constraint forall(t in STAFF)(sum(c in CALL)(bool2int(first_shift[c, t])) <= 1);
constraint forall(t in STAFF, c in CALL)(not after[c, c, t] /\ not own_used[c, c, t] /\ not lift[c, c, t] /\ leg_mins[c, c, t] = 0);
constraint forall(a, b in CALL, t in STAFF where a != b /\ not leg_possible(a, b, t))(not after[a, b, t] /\ not own_used[a, b, t] /\ not lift[a, b, t] /\ leg_mins[a, b, t] = 0);
% One at a time; Travel, Taxi and Lift on the journey between two calls
constraint forall(a, b in CALL, t in STAFF where leg_possible(a, b, t))(
    let { var int: depart = start_time[a] + minutes[a] - early_leave_min[a, t];
          opt int: own = own_mins(place(a), place(b), t);
          opt int: cab = taxi_mins(place(a), place(b)) } in
    (after[a, b, t] -> (
        start_time[b] >= depart /\
        depart + leg_mins[a, b, t] <= start_time[b] + late_mins[b, t] /\
        bool2int(own_used[a, b, t]) + bool2int(taxi_journey[b, t]) + bool2int(lift[a, b, t]) = 1 /\
        (if occurs(own) then (own_used[a, b, t] -> leg_mins[a, b, t] = deopt(own)) else not own_used[a, b, t] endif) /\
        (if occurs(cab) then (taxi_journey[b, t] -> leg_mins[a, b, t] = deopt(cab)) /\ (lift[a, b, t] -> leg_mins[a, b, t] = deopt(cab)) else not taxi_journey[b, t] /\ not lift[a, b, t] endif) /\
        (place(a) = place(b) -> (not taxi_journey[b, t] /\ not lift[a, b, t])))) /\
    (not after[a, b, t] -> (leg_mins[a, b, t] = 0 /\ not own_used[a, b, t] /\ not lift[a, b, t])));
constraint forall(a, b in CALL, r, d in STAFF where not rule_lift \/ not ride_possible(a, b, r, d))(not ride[a, b, r, d]);
constraint forall(a, b in CALL, r, d in STAFF where ride_possible(a, b, r, d))(
    ride[a, b, r, d] -> (after[a, b, r] /\ after[a, b, d] /\ lift[a, b, r] /\
        start_time[a] + minutes[a] - early_leave_min[a, r] + leg_mins[a, b, r] = start_time[a] + minutes[a] - early_leave_min[a, d] + leg_mins[a, b, d]));
constraint forall(a, b in CALL, r in STAFF where a != b)(lift[a, b, r] -> sum(d in STAFF)(bool2int(ride[a, b, r, d])) >= 1);
constraint forall(a, b in CALL, d in STAFF where a != b /\ driver(d))(sum(r in STAFF)(bool2int(ride[a, b, r, d])) <= 1);
% First call: from home or the night's place, by own transport or taxi; after a night, no earlier than its end plus the journey
constraint forall(c in CALL, t in STAFF where allowed(c, t))(
    let { opt int: own = own_mins(start_place(t), place(c), t);
          opt int: cab = taxi_mins(start_place(t), place(c)) } in
    (first_shift[c, t] -> (
        bool2int(home_own[c, t]) + bool2int(taxi_journey[c, t]) = 1 /\
        (if occurs(own) then (home_own[c, t] -> home_mins[c, t] = deopt(own)) else not home_own[c, t] endif) /\
        (if occurs(cab) then (taxi_journey[c, t] -> home_mins[c, t] = deopt(cab)) else not taxi_journey[c, t] endif) /\
        (start_place(t) = place(c) -> not taxi_journey[c, t]) /\
        (if occurs(night_end[t]) then start_time[c] + late_mins[c, t] >= deopt(night_end[t]) + home_mins[c, t] else true endif))) /\
    (not first_shift[c, t] -> (home_mins[c, t] = 0 /\ not home_own[c, t])));
constraint forall(c in CALL, t in STAFF where not allowed(c, t))(home_mins[c, t] = 0 /\ not home_own[c, t]);
% Same service user
constraint forall(u in USER where occurs(gap_same_user))(
    let { array[int] of int: order = sort_by([c | c in CALL where call_user[c] = u /\ not call_block[c]], [call_earliest[c] | c in CALL where call_user[c] = u /\ not call_block[c]]) } in
    forall(i in 1..length(order) - 1)(start_time[order[i + 1]] - start_time[order[i]] >= min(deopt(gap_same_user), call_earliest[order[i + 1]] - call_earliest[order[i]])));
constraint forall(u in USER where occurs(user_per_carer[u]), t in STAFF)(sum(c in CALL where call_user[c] = u)(bool2int(covered[c, t])) <= deopt(user_per_carer[u]));
constraint forall(u in USER where occurs(user_distinct[u]))(sum(t in STAFF)(bool2int(exists(c in CALL where call_user[c] = u)(covered[c, t]))) <= deopt(user_distinct[u]));
% Break
constraint forall(t in STAFF, c in CALL)(first_shift[c, t] -> stretch_start[c, t] = start_time[c]);
constraint forall(t in STAFF where rule_break /\ occurs(staff_break[t]) /\ occurs(staff_stretch[t]), a, b in CALL where leg_possible(a, b, t))(
    let { var bool: rested = start_time[b] - (start_time[a] + minutes[a] - early_leave_min[a, t]) - leg_mins[a, b, t] >= deopt(staff_break[t]) } in
    (after[a, b, t] /\ rested -> stretch_start[b, t] = start_time[b]) /\
    (after[a, b, t] /\ not rested -> (stretch_start[b, t] = stretch_start[a, t] /\ start_time[b] + minutes[b] <= stretch_start[a, t] + deopt(staff_stretch[t]))));
% Night rest
constraint forall(n, c in CALL, t in STAFF where occurs(night_rest_hours) /\ occurs(call_part[n]) /\ deopt(call_part[n]) = NIGHT /\ c != n /\ allowed(n, t) /\ allowed(c, t))(
    (covered[n, t] /\ covered[c, t]) -> start_time[c] + minutes[c] - early_leave_min[c, t] + NIGHT_REST <= start_time[n]);
% Longest stretch
constraint forall(c in CALL, t in STAFF where occurs(stretch_hours))(not covered[c, t] -> worked[c, t] = 0);
constraint forall(c in CALL, t in STAFF where occurs(stretch_hours))(first_shift[c, t] -> worked[c, t] = minutes[c] - early_leave_min[c, t] +
    (if occurs(night_end[t]) then bool2int(start_time[c] - deopt(night_end[t]) < REST) * deopt(night_length[t]) else 0 endif));
constraint forall(a, b in CALL, t in STAFF where occurs(stretch_hours) /\ leg_possible(a, b, t))(
    let { var bool: rested = start_time[b] - (start_time[a] + minutes[a] - early_leave_min[a, t]) >= REST } in
    (after[a, b, t] /\ rested -> worked[b, t] = minutes[b] - early_leave_min[b, t]) /\
    (after[a, b, t] /\ not rested -> worked[b, t] = worked[a, t] + minutes[b] - early_leave_min[b, t]));
% Goal: the lowest total cost
constraint forall(t in STAFF where staff_travel_at_most[t] > 0)(sum(a, b in CALL)(leg_mins[a, b, t]) + sum(c in CALL)(home_mins[c, t]) <= sum(a, b in CALL)(leg_mins[a, b, staff_travel_at_most[t]]) + sum(c in CALL)(home_mins[c, staff_travel_at_most[t]]));
constraint penalty =
    sum(c in CALL)(cost_missing * call_weight[c] * uncovered[c]) +
    sum(c in CALL where call_carers[c] >= 2)(cost(cost_partial) * bool2int(uncovered[c] > 0 /\ uncovered[c] < call_carers[c])) +
    sum(c in CALL)(cost_outside * max(0, max(call_earliest[c] - start_time[c], start_time[c] - call_latest[c]))) +
    sum(c in CALL where occurs(call_ideal[c]))(cost(cost_ideal) * abs(start_time[c] - deopt(call_ideal[c]))) +
    sum(c in CALL, t in STAFF)(cost_late * late_mins[c, t] + cost(cost_early) * early_leave_min[c, t] + cost(cost_taxi) * bool2int(taxi_journey[c, t])) +
    sum(c in CALL, t in STAFF)(staff_avoid_minutes[t] * (if call_block[c] then minutes[c] else call_length[c] endif) * bool2int(covered[c, t])) +
    sum(t in STAFF)(staff_avoid_travel[t] * (sum(a, b in CALL)(leg_mins[a, b, t]) + sum(c in CALL)(home_mins[c, t]))) +
    cost_travel * (sum(a, b in CALL, t in STAFF)(leg_mins[a, b, t]) + sum(c in CALL, t in STAFF)(home_mins[c, t]));
solve minimize penalty;
output ["\(fix(penalty))" ++ concat([" \(c) \(t) \(fix(start_time[c]))" ++ (if call_block[c] then "+\(fix(minutes[c]))" else "" endif) | c in CALL, t in STAFF where fix(covered[c, t])])];
