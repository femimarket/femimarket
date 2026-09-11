% --- INPUT DATA SCHEMAS ---
enum Staffs;
enum Shifts;

array[Shifts] of int: capacity;
array[Staffs, Shifts] of bool: shift_blacklists;
array[Staffs, Staffs] of bool: pair_blacklists;

% --- DECISION VARIABLES ---
% Binary matrix: assignment[staff, shift] = true / false
array[Staffs, Shifts] of var bool: assignment;

% --- CONSTRAINTS ---

% 1. Capacity Constraint: Total assigned staffs cannot exceed shift capacity
constraint forall(s in Shifts)(
    sum(c in Staffs)(bool2int(assignment[c, s])) <= capacity[s]
);

% 2. Shift Blacklist: Force assignment to false if staff is blacklisted
constraint forall(c in Staffs, s in Shifts where shift_blacklists[c, s])(
    assignment[c, s] == false
);

% 3. Pair Blacklist: Prevent co-workers from sharing any shift
constraint forall(c1, c2 in Staffs, s in Shifts where pair_blacklists[c1, c2])(
    assignment[c1, s] + assignment[c2, s] <= 1
);

% --- OBJECTIVE ---
solve maximize sum(c in Staffs, s in Shifts)(bool2int(assignment[c, s]));
