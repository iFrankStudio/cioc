// C39-R24e: failure evidence memory and paid retry gating.
// R24d native 47514399423 source bcbf6e1: 23 tests pass. Hard-first
// 6M no cap exhausted; fixed and balance escalation sold 12/16 and
// seller net -1344843/-1344891, four repeat failed 2M investments.
// Easy-first escalation sold 16/16 +459387; fixed cap 12/16.
// R24e compares fixed cap with same-code failure-memory effect.
// Store actual consumed credits since entry and all 24 training labels
// only after a candidate-boundary yield, in a one-record bounded slot.
// On cold miss, compare exact labels; policy5 requires enough current
// credit to try twice the previous measured spend plus 50k; otherwise
// decline immediately. Policy3 executes the same lookup/store but ignores
// match. No free task identity, no semantic equivalence guarantee, no
// retained search frontier, no learned threshold. Doubling is a
// researcher-authored heuristic; same known demand orders, not blind.
// Both arms enlarge total capacity to 3584 for code+24 data cells.
// Existing wake protocol and fallback accounting unchanged. B3/B4 NOT_MET.
fn r24e_failure_memory_lives(tag:&str,streams:&[Vec<usize>],policies:&[i64]){
 r24_paid_demand_lives(tag,streams,policies,1_000_000);
}
fn r24_paid_demand_lives(tag:&str,streams:&[Vec<usize>],policies:&[i64],hard_reward:i64){
 let cold=r23e_cold_costs();
 let tasks=[vec![1,4,2,5,1],vec![5,0,0,4,4],vec![0,0,0,3,4],vec![2,5,3,4,3]];
 let challenge=[[12,1,-4],[-11,2,7],[13,-4,-10]];
 let sleeping=true;
 for seller_initial in [6_000_000_u64]{
 for (stream,demand) in streams.iter().enumerate(){
 for &policy in policies{
  let mut code=actor();
  for pc in [809,812,1617,1653,1908]{code[pc]=Op::Write{address:3,value:0,next:2181};}
  code.extend([Op::Const{dst:3,value:65,next:2182},Op::Read{dst:0,address:3,next:2183},Op::Branch{test:0,nonzero:2182,zero:496}]);
  // A staged customer may return its remaining budget to the shared
  // pool and wait at zero credits. The seller pays a one-credit wake
  // transfer only after publishing a terminal status. No kernel change.
  // Cell344 is the current sleeping customer's PID, zero for training
  // and polling controls. One customer at a time; pool is not escrow.
  assert_eq!(code.len(),2184);
  for pc in [809,812,1617,1653,1908]{code[pc]=Op::Write{address:3,value:0,next:2184};}
  code.extend([
   Op::Const{dst:3,value:344,next:2185},
   Op::Read{dst:2,address:3,next:2186},
   Op::Branch{test:2,nonzero:2187,zero:2181},
   Op::Const{dst:3,value:1,next:2188},
   Op::TransferCompute{recipient:2,amount:3,next:2181},
  ]);
  assert_eq!(code.len(),2189);
  // Paid private balance gate on candidate enumeration, after emitting
  // the candidate marker but before evaluation. Preserve a 1M working
  // reserve when enabled; training uses the same law. No task ID or
  // future demand is given to the actor. The gate is not a hard floor
  // (recognition/replay and final verification have separate costs).
  code[417]=Op::Write{address:3,value:0,next:2189};
  code.extend([
   Op::SenseOwnCredits{dst:0,next:2190},
   Op::Const{dst:3,value:345,next:2191},
   Op::Read{dst:1,address:3,next:2192},
   Op::LessThan{dst:2,lhs:0,rhs:1,next:2193},
   Op::Branch{test:2,nonzero:1906,zero:549},
  ]);
  assert_eq!(code.len(),2194);
  // policy 0 no reserve; 1 constant reserve; 2 activate reserve
  // only after observed net credit gain in the paid acknowledgement.
  // Read the actual balance, not the buyer's asserted receipt.
  // Receipt occurs before ack cell65 is cleared by the buyer.
  code[2181]=Op::SenseOwnCredits{dst:0,next:2194};
  code[2183]=Op::Branch{test:0,nonzero:2182,zero:2198};
  code.extend([
   Op::Const{dst:3,value:346,next:2195},
   Op::Write{address:3,value:0,next:2196},
   Op::Const{dst:3,value:65,next:2182},
   Op::Const{dst:0,value:0,next:496}, // unused padding, stable indices
   Op::SenseOwnCredits{dst:0,next:2199},
   Op::Const{dst:3,value:346,next:2200},
   Op::Read{dst:1,address:3,next:2201},
   Op::Sub{dst:0,lhs:0,rhs:1,next:2202},
   Op::Const{dst:1,value:500_000,next:2203},
   Op::LessThan{dst:2,lhs:1,rhs:0,next:2204},
   Op::Branch{test:2,nonzero:2205,zero:496},
   Op::Const{dst:3,value:347,next:2206},
   Op::Read{dst:0,address:3,next:2207},
   Op::Const{dst:1,value:2,next:2208},
   Op::Sub{dst:2,lhs:0,rhs:1,next:2209},
   Op::Branch{test:2,nonzero:496,zero:2210},
   Op::Const{dst:3,value:345,next:2211},
   Op::Read{dst:0,address:3,next:2212},
   Op::Branch{test:0,nonzero:496,zero:2213},
   Op::Const{dst:0,value:1_000_000,next:2214},
   Op::Write{address:3,value:0,next:496},
  ]);
  assert_eq!(code.len(),2215);
  // Meter each request from actual private credits at entry. Policy 0
  // has no floor; 3 permits a 2M expenditure; 4 permits the same 2M
  // below 11M credits, otherwise permits spending down to 500k.
  // Both capped arms retain at least a 50k candidate-boundary floor.
  // No target identifier, future demand, or free cost estimate.
  code[496]=Op::SenseOwnCredits{dst:0,next:2215};
  code.extend([
   Op::Const{dst:3,value:347,next:2216},
   Op::Read{dst:1,address:3,next:2217},
   Op::Branch{test:1,nonzero:2218,zero:2229},
   Op::Const{dst:2,value:4,next:2219},
   Op::Sub{dst:2,lhs:1,rhs:2,next:2220},
   Op::Branch{test:2,nonzero:2224,zero:2221},
   Op::Const{dst:1,value:11_000_000,next:2222},
   Op::LessThan{dst:2,lhs:0,rhs:1,next:2223},
   Op::Branch{test:2,nonzero:2224,zero:2230},
   Op::Const{dst:1,value:2_000_000,next:2225},
   Op::Sub{dst:0,lhs:0,rhs:1,next:2231},
   Op::Const{dst:3,value:345,next:2227},
   Op::Write{address:3,value:0,next:2228},
   Op::Const{dst:0,value:0,next:497},
   Op::Const{dst:0,value:0,next:2226},
   Op::Const{dst:0,value:500_000,next:2226},
   Op::Const{dst:1,value:50_000,next:2232},
   Op::LessThan{dst:2,lhs:0,rhs:1,next:2233},
   Op::Branch{test:2,nonzero:2234,zero:2226},
   Op::Const{dst:0,value:50_000,next:2226},
  ]);
  assert_eq!(code.len(),2235);
  // Same metered signature comparison and failure storage in both arms.
  // Policy 3 ignores matched failure evidence, policy 5 uses it.
  code[496]=Op::SenseOwnCredits{dst:0,next:2235};
  code[1736]=Op::Const{dst:0,value:0,next:2237};
  code[2193]=Op::Branch{test:2,nonzero:2403,zero:549};
  code.extend([
   Op::Const{dst:3,value:348,next:2236},
   Op::Write{address:3,value:0,next:2215},
   Op::Const{dst:3,value:349,next:2238},
   Op::Read{dst:0,address:3,next:2239},
   Op::Branch{test:0,nonzero:2240,zero:2402},
   Op::Const{dst:3,value:2003,next:2241},
   Op::Read{dst:0,address:3,next:2242},
   Op::Const{dst:3,value:2500,next:2243},
   Op::Read{dst:1,address:3,next:2244},
   Op::Sub{dst:2,lhs:0,rhs:1,next:2245},
   Op::Branch{test:2,nonzero:2402,zero:2246},
   Op::Const{dst:3,value:2007,next:2247},
   Op::Read{dst:0,address:3,next:2248},
   Op::Const{dst:3,value:2501,next:2249},
   Op::Read{dst:1,address:3,next:2250},
   Op::Sub{dst:2,lhs:0,rhs:1,next:2251},
   Op::Branch{test:2,nonzero:2402,zero:2252},
   Op::Const{dst:3,value:2011,next:2253},
   Op::Read{dst:0,address:3,next:2254},
   Op::Const{dst:3,value:2502,next:2255},
   Op::Read{dst:1,address:3,next:2256},
   Op::Sub{dst:2,lhs:0,rhs:1,next:2257},
   Op::Branch{test:2,nonzero:2402,zero:2258},
   Op::Const{dst:3,value:2015,next:2259},
   Op::Read{dst:0,address:3,next:2260},
   Op::Const{dst:3,value:2503,next:2261},
   Op::Read{dst:1,address:3,next:2262},
   Op::Sub{dst:2,lhs:0,rhs:1,next:2263},
   Op::Branch{test:2,nonzero:2402,zero:2264},
   Op::Const{dst:3,value:2019,next:2265},
   Op::Read{dst:0,address:3,next:2266},
   Op::Const{dst:3,value:2504,next:2267},
   Op::Read{dst:1,address:3,next:2268},
   Op::Sub{dst:2,lhs:0,rhs:1,next:2269},
   Op::Branch{test:2,nonzero:2402,zero:2270},
   Op::Const{dst:3,value:2023,next:2271},
   Op::Read{dst:0,address:3,next:2272},
   Op::Const{dst:3,value:2505,next:2273},
   Op::Read{dst:1,address:3,next:2274},
   Op::Sub{dst:2,lhs:0,rhs:1,next:2275},
   Op::Branch{test:2,nonzero:2402,zero:2276},
   Op::Const{dst:3,value:2027,next:2277},
   Op::Read{dst:0,address:3,next:2278},
   Op::Const{dst:3,value:2506,next:2279},
   Op::Read{dst:1,address:3,next:2280},
   Op::Sub{dst:2,lhs:0,rhs:1,next:2281},
   Op::Branch{test:2,nonzero:2402,zero:2282},
   Op::Const{dst:3,value:2031,next:2283},
   Op::Read{dst:0,address:3,next:2284},
   Op::Const{dst:3,value:2507,next:2285},
   Op::Read{dst:1,address:3,next:2286},
   Op::Sub{dst:2,lhs:0,rhs:1,next:2287},
   Op::Branch{test:2,nonzero:2402,zero:2288},
   Op::Const{dst:3,value:2035,next:2289},
   Op::Read{dst:0,address:3,next:2290},
   Op::Const{dst:3,value:2508,next:2291},
   Op::Read{dst:1,address:3,next:2292},
   Op::Sub{dst:2,lhs:0,rhs:1,next:2293},
   Op::Branch{test:2,nonzero:2402,zero:2294},
   Op::Const{dst:3,value:2039,next:2295},
   Op::Read{dst:0,address:3,next:2296},
   Op::Const{dst:3,value:2509,next:2297},
   Op::Read{dst:1,address:3,next:2298},
   Op::Sub{dst:2,lhs:0,rhs:1,next:2299},
   Op::Branch{test:2,nonzero:2402,zero:2300},
   Op::Const{dst:3,value:2043,next:2301},
   Op::Read{dst:0,address:3,next:2302},
   Op::Const{dst:3,value:2510,next:2303},
   Op::Read{dst:1,address:3,next:2304},
   Op::Sub{dst:2,lhs:0,rhs:1,next:2305},
   Op::Branch{test:2,nonzero:2402,zero:2306},
   Op::Const{dst:3,value:2047,next:2307},
   Op::Read{dst:0,address:3,next:2308},
   Op::Const{dst:3,value:2511,next:2309},
   Op::Read{dst:1,address:3,next:2310},
   Op::Sub{dst:2,lhs:0,rhs:1,next:2311},
   Op::Branch{test:2,nonzero:2402,zero:2312},
   Op::Const{dst:3,value:2051,next:2313},
   Op::Read{dst:0,address:3,next:2314},
   Op::Const{dst:3,value:2512,next:2315},
   Op::Read{dst:1,address:3,next:2316},
   Op::Sub{dst:2,lhs:0,rhs:1,next:2317},
   Op::Branch{test:2,nonzero:2402,zero:2318},
   Op::Const{dst:3,value:2055,next:2319},
   Op::Read{dst:0,address:3,next:2320},
   Op::Const{dst:3,value:2513,next:2321},
   Op::Read{dst:1,address:3,next:2322},
   Op::Sub{dst:2,lhs:0,rhs:1,next:2323},
   Op::Branch{test:2,nonzero:2402,zero:2324},
   Op::Const{dst:3,value:2059,next:2325},
   Op::Read{dst:0,address:3,next:2326},
   Op::Const{dst:3,value:2514,next:2327},
   Op::Read{dst:1,address:3,next:2328},
   Op::Sub{dst:2,lhs:0,rhs:1,next:2329},
   Op::Branch{test:2,nonzero:2402,zero:2330},
   Op::Const{dst:3,value:2063,next:2331},
   Op::Read{dst:0,address:3,next:2332},
   Op::Const{dst:3,value:2515,next:2333},
   Op::Read{dst:1,address:3,next:2334},
   Op::Sub{dst:2,lhs:0,rhs:1,next:2335},
   Op::Branch{test:2,nonzero:2402,zero:2336},
   Op::Const{dst:3,value:2067,next:2337},
   Op::Read{dst:0,address:3,next:2338},
   Op::Const{dst:3,value:2516,next:2339},
   Op::Read{dst:1,address:3,next:2340},
   Op::Sub{dst:2,lhs:0,rhs:1,next:2341},
   Op::Branch{test:2,nonzero:2402,zero:2342},
   Op::Const{dst:3,value:2071,next:2343},
   Op::Read{dst:0,address:3,next:2344},
   Op::Const{dst:3,value:2517,next:2345},
   Op::Read{dst:1,address:3,next:2346},
   Op::Sub{dst:2,lhs:0,rhs:1,next:2347},
   Op::Branch{test:2,nonzero:2402,zero:2348},
   Op::Const{dst:3,value:2075,next:2349},
   Op::Read{dst:0,address:3,next:2350},
   Op::Const{dst:3,value:2518,next:2351},
   Op::Read{dst:1,address:3,next:2352},
   Op::Sub{dst:2,lhs:0,rhs:1,next:2353},
   Op::Branch{test:2,nonzero:2402,zero:2354},
   Op::Const{dst:3,value:2079,next:2355},
   Op::Read{dst:0,address:3,next:2356},
   Op::Const{dst:3,value:2519,next:2357},
   Op::Read{dst:1,address:3,next:2358},
   Op::Sub{dst:2,lhs:0,rhs:1,next:2359},
   Op::Branch{test:2,nonzero:2402,zero:2360},
   Op::Const{dst:3,value:2083,next:2361},
   Op::Read{dst:0,address:3,next:2362},
   Op::Const{dst:3,value:2520,next:2363},
   Op::Read{dst:1,address:3,next:2364},
   Op::Sub{dst:2,lhs:0,rhs:1,next:2365},
   Op::Branch{test:2,nonzero:2402,zero:2366},
   Op::Const{dst:3,value:2087,next:2367},
   Op::Read{dst:0,address:3,next:2368},
   Op::Const{dst:3,value:2521,next:2369},
   Op::Read{dst:1,address:3,next:2370},
   Op::Sub{dst:2,lhs:0,rhs:1,next:2371},
   Op::Branch{test:2,nonzero:2402,zero:2372},
   Op::Const{dst:3,value:2091,next:2373},
   Op::Read{dst:0,address:3,next:2374},
   Op::Const{dst:3,value:2522,next:2375},
   Op::Read{dst:1,address:3,next:2376},
   Op::Sub{dst:2,lhs:0,rhs:1,next:2377},
   Op::Branch{test:2,nonzero:2402,zero:2378},
   Op::Const{dst:3,value:2095,next:2379},
   Op::Read{dst:0,address:3,next:2380},
   Op::Const{dst:3,value:2523,next:2381},
   Op::Read{dst:1,address:3,next:2382},
   Op::Sub{dst:2,lhs:0,rhs:1,next:2383},
   Op::Branch{test:2,nonzero:2402,zero:2384},
   Op::Const{dst:3,value:347,next:2385},
   Op::Read{dst:0,address:3,next:2386},
   Op::Const{dst:1,value:5,next:2387},
   Op::Sub{dst:2,lhs:0,rhs:1,next:2388},
   Op::Branch{test:2,nonzero:2402,zero:2389},
   Op::SenseOwnCredits{dst:0,next:2390},
   Op::Const{dst:3,value:349,next:2391},
   Op::Read{dst:1,address:3,next:2392},
   Op::Add{dst:2,lhs:1,rhs:1,next:2393},
   Op::Const{dst:3,value:50000,next:2394},
   Op::Add{dst:2,lhs:2,rhs:3,next:2395},
   Op::LessThan{dst:3,lhs:0,rhs:2,next:2396},
   Op::Branch{test:3,nonzero:1906,zero:2397},
   Op::Sub{dst:0,lhs:0,rhs:2,next:2398},
   Op::Const{dst:1,value:50000,next:2399},
   Op::Add{dst:0,lhs:0,rhs:1,next:2400},
   Op::Const{dst:3,value:345,next:2401},
   Op::Write{address:3,value:0,next:2402},
   Op::Const{dst:0,value:0,next:1737},
   Op::SenseOwnCredits{dst:0,next:2404},
   Op::Const{dst:3,value:348,next:2405},
   Op::Read{dst:1,address:3,next:2406},
   Op::Sub{dst:0,lhs:1,rhs:0,next:2407},
   Op::Const{dst:3,value:349,next:2408},
   Op::Write{address:3,value:0,next:2409},
   Op::Const{dst:3,value:2003,next:2410},
   Op::Read{dst:0,address:3,next:2411},
   Op::Const{dst:3,value:2500,next:2412},
   Op::Write{address:3,value:0,next:2413},
   Op::Const{dst:3,value:2007,next:2414},
   Op::Read{dst:0,address:3,next:2415},
   Op::Const{dst:3,value:2501,next:2416},
   Op::Write{address:3,value:0,next:2417},
   Op::Const{dst:3,value:2011,next:2418},
   Op::Read{dst:0,address:3,next:2419},
   Op::Const{dst:3,value:2502,next:2420},
   Op::Write{address:3,value:0,next:2421},
   Op::Const{dst:3,value:2015,next:2422},
   Op::Read{dst:0,address:3,next:2423},
   Op::Const{dst:3,value:2503,next:2424},
   Op::Write{address:3,value:0,next:2425},
   Op::Const{dst:3,value:2019,next:2426},
   Op::Read{dst:0,address:3,next:2427},
   Op::Const{dst:3,value:2504,next:2428},
   Op::Write{address:3,value:0,next:2429},
   Op::Const{dst:3,value:2023,next:2430},
   Op::Read{dst:0,address:3,next:2431},
   Op::Const{dst:3,value:2505,next:2432},
   Op::Write{address:3,value:0,next:2433},
   Op::Const{dst:3,value:2027,next:2434},
   Op::Read{dst:0,address:3,next:2435},
   Op::Const{dst:3,value:2506,next:2436},
   Op::Write{address:3,value:0,next:2437},
   Op::Const{dst:3,value:2031,next:2438},
   Op::Read{dst:0,address:3,next:2439},
   Op::Const{dst:3,value:2507,next:2440},
   Op::Write{address:3,value:0,next:2441},
   Op::Const{dst:3,value:2035,next:2442},
   Op::Read{dst:0,address:3,next:2443},
   Op::Const{dst:3,value:2508,next:2444},
   Op::Write{address:3,value:0,next:2445},
   Op::Const{dst:3,value:2039,next:2446},
   Op::Read{dst:0,address:3,next:2447},
   Op::Const{dst:3,value:2509,next:2448},
   Op::Write{address:3,value:0,next:2449},
   Op::Const{dst:3,value:2043,next:2450},
   Op::Read{dst:0,address:3,next:2451},
   Op::Const{dst:3,value:2510,next:2452},
   Op::Write{address:3,value:0,next:2453},
   Op::Const{dst:3,value:2047,next:2454},
   Op::Read{dst:0,address:3,next:2455},
   Op::Const{dst:3,value:2511,next:2456},
   Op::Write{address:3,value:0,next:2457},
   Op::Const{dst:3,value:2051,next:2458},
   Op::Read{dst:0,address:3,next:2459},
   Op::Const{dst:3,value:2512,next:2460},
   Op::Write{address:3,value:0,next:2461},
   Op::Const{dst:3,value:2055,next:2462},
   Op::Read{dst:0,address:3,next:2463},
   Op::Const{dst:3,value:2513,next:2464},
   Op::Write{address:3,value:0,next:2465},
   Op::Const{dst:3,value:2059,next:2466},
   Op::Read{dst:0,address:3,next:2467},
   Op::Const{dst:3,value:2514,next:2468},
   Op::Write{address:3,value:0,next:2469},
   Op::Const{dst:3,value:2063,next:2470},
   Op::Read{dst:0,address:3,next:2471},
   Op::Const{dst:3,value:2515,next:2472},
   Op::Write{address:3,value:0,next:2473},
   Op::Const{dst:3,value:2067,next:2474},
   Op::Read{dst:0,address:3,next:2475},
   Op::Const{dst:3,value:2516,next:2476},
   Op::Write{address:3,value:0,next:2477},
   Op::Const{dst:3,value:2071,next:2478},
   Op::Read{dst:0,address:3,next:2479},
   Op::Const{dst:3,value:2517,next:2480},
   Op::Write{address:3,value:0,next:2481},
   Op::Const{dst:3,value:2075,next:2482},
   Op::Read{dst:0,address:3,next:2483},
   Op::Const{dst:3,value:2518,next:2484},
   Op::Write{address:3,value:0,next:2485},
   Op::Const{dst:3,value:2079,next:2486},
   Op::Read{dst:0,address:3,next:2487},
   Op::Const{dst:3,value:2519,next:2488},
   Op::Write{address:3,value:0,next:2489},
   Op::Const{dst:3,value:2083,next:2490},
   Op::Read{dst:0,address:3,next:2491},
   Op::Const{dst:3,value:2520,next:2492},
   Op::Write{address:3,value:0,next:2493},
   Op::Const{dst:3,value:2087,next:2494},
   Op::Read{dst:0,address:3,next:2495},
   Op::Const{dst:3,value:2521,next:2496},
   Op::Write{address:3,value:0,next:2497},
   Op::Const{dst:3,value:2091,next:2498},
   Op::Read{dst:0,address:3,next:2499},
   Op::Const{dst:3,value:2522,next:2500},
   Op::Write{address:3,value:0,next:2501},
   Op::Const{dst:3,value:2095,next:2502},
   Op::Read{dst:0,address:3,next:2503},
   Op::Const{dst:3,value:2523,next:2504},
   Op::Write{address:3,value:0,next:1906},
  ]);
  assert_eq!(code.len(),2505);
  if policies.contains(&6){
   // R24g only: policy6 retains failure signature and cost but
   // refuses matched failures indefinitely. Both R24g arms use
   // identical extra decision nodes, no host verdict.
   code[2388]=Op::Branch{test:2,nonzero:2505,zero:2389};
   code.extend([
    Op::Const{dst:1,value:6,next:2506},
    Op::Sub{dst:2,lhs:0,rhs:1,next:2507},
    Op::Branch{test:2,nonzero:2402,zero:1906},
   ]);
   assert_eq!(code.len(),2508);
  }
  if policies.contains(&7)||policies.contains(&8){
   // Count matches to the current failed signature, not all arrivals.
   // Both controls incur the same bookkeeping; only policy7 uses it.
   assert_eq!(code.len(),2508);
   code[2236]=Op::Write{address:3,value:0,next:2508};
   code[2384]=Op::Const{dst:3,value:350,next:2511};
   code[2408]=Op::Write{address:3,value:0,next:2520};
   code[2507]=Op::Branch{test:2,nonzero:2526,zero:1906};
   code.extend([
    Op::Const{dst:1,value:0,next:2509},
    Op::Const{dst:3,value:351,next:2510},
    Op::Write{address:3,value:1,next:2215},
    Op::Read{dst:0,address:3,next:2512},
    Op::Const{dst:1,value:1,next:2513},
    Op::Add{dst:0,lhs:0,rhs:1,next:2514},
    Op::Write{address:3,value:0,next:2515},
    Op::Const{dst:3,value:351,next:2516},
    Op::Write{address:3,value:1,next:2517},
    Op::Const{dst:3,value:347,next:2385},
    Op::Const{dst:0,value:0,next:2402}, // padding
    Op::Const{dst:0,value:0,next:2402}, // padding
    Op::Const{dst:3,value:351,next:2521},
    Op::Read{dst:0,address:3,next:2522},
    Op::Branch{test:0,nonzero:2409,zero:2523},
    Op::Const{dst:0,value:1,next:2524},
    Op::Const{dst:3,value:350,next:2525},
    Op::Write{address:3,value:0,next:2409},
    Op::Const{dst:3,value:350,next:2527},
    Op::Read{dst:0,address:3,next:2528},
    Op::Const{dst:1,value:9,next:2529},
    Op::LessThan{dst:2,lhs:0,rhs:1,next:2530},
    Op::Branch{test:2,nonzero:1906,zero:2389},
   ]);
   assert_eq!(code.len(),2531);
  }
  let quoted=policies.contains(&8);
  if quoted{
   // Same bookkeeping and initial graph for every quoted arm.
   // Sum announced offers matching the current failure record.
   // Past offers are not receivables or predictions of future demand.
   assert_eq!(code.len(),2531);
   code[2517]=Op::Const{dst:3,value:354,next:2531};
   code[2525]=Op::Write{address:3,value:0,next:2537};
   code[2526]=Op::Const{dst:3,value:347,next:2541};
   code.extend([
    Op::Read{dst:0,address:3,next:2532},
    Op::Const{dst:3,value:355,next:2533},
    Op::Read{dst:1,address:3,next:2534},
    Op::Add{dst:0,lhs:0,rhs:1,next:2535},
    Op::Write{address:3,value:0,next:2536},
    Op::Const{dst:3,value:347,next:2385},
    Op::Const{dst:3,value:354,next:2538},
    Op::Read{dst:0,address:3,next:2539},
    Op::Const{dst:3,value:355,next:2540},
    Op::Write{address:3,value:0,next:2409},
    Op::Read{dst:0,address:3,next:2542},
    Op::Const{dst:1,value:8,next:2543},
    Op::Sub{dst:2,lhs:0,rhs:1,next:2544},
    Op::Branch{test:2,nonzero:2554,zero:2545},
    Op::Const{dst:3,value:349,next:2546},
    Op::Read{dst:0,address:3,next:2547},
    Op::Add{dst:0,lhs:0,rhs:0,next:2548},
    Op::Add{dst:0,lhs:0,rhs:0,next:2549},
    Op::Const{dst:3,value:355,next:2550},
    Op::Read{dst:1,address:3,next:2551},
    Op::LessThan{dst:2,lhs:1,rhs:0,next:2552},
    Op::Branch{test:2,nonzero:1906,zero:2389},
    Op::Const{dst:0,value:0,next:2402}, // padding
    Op::Const{dst:3,value:350,next:2527},
   ]);
   assert_eq!(code.len(),2555);
  }
  let mut w=World::with_strict_capacity(768,2560,3584).with_reclaim_halted_processes();
  let buyer_initial=16_000_000_u64;let customers=demand.len() as u64;
  let initial=seller_initial+customers*buyer_initial;let mut pending=customers*buyer_initial;
  w.load(Process::new(1,code,seller_initial)).unwrap();
  for(k,v)in [(53,3),(316,1),(317,0),(318,2000),(323,5),(328,2),(65,0),(344,0),(345,if policy==1{1_000_000}else{0}),(346,0),(347,policy),(348,0),(349,0)]{set(&mut w,k,v);}
  if policies.contains(&7){set(&mut w,350,0);set(&mut w,351,0);}
  if quoted{set(&mut w,354,0);set(&mut w,355,0);}
  for(j,v)in TABLE.iter().copied().enumerate(){set(&mut w,500+j as i64,v)}
  for(j,[x,y])in COLS.iter().copied().enumerate(){let b=1000+11*j as i64;set(&mut w,b,x);set(&mut w,b+1,y);for k in 0..9{set(&mut w,b+2+k,i64::from(!TRAIN.contains(&[k-4,x,y])));}}
  let(mut total,mut seller_steps,mut buyer_steps,mut transfers,mut sales)=(0_u64,0_u64,0_u64,0_u64,0_u64);
  let(mut sunk,mut reference,mut buyer_cost,mut positive_customers,mut correct_sales)=(0_u64,0_u64,0_u64,0_u64,0_u64);
  let(mut refusals,mut fallback,mut reuse_sales,mut learned_sales)=(0_u64,0_u64,0_u64,0_u64);
  let(mut wakes,mut deposits,mut draws)=(0_u64,0_u64,0_u64);let reserve_activations=0_u64;let mut hard_failures=0_u64;let mut hard_sales=0_u64;let mut hard_recovered=false;let mut reserve_yields=0_u64;let mut memory_skips=0_u64;let mut retries=0_u64;let mut records=0_u64;let mut exhausted=false;let mut attempted=0_u64;let mut stranded=0_u64;
  'life:
  for epoch in 0..customers{
   let training=false;let index=demand[epoch as usize];let p=&tasks[index];
   let reward=if index==1{hard_reward}else{1_000_000_i64};
   for(j,v)in TRAIN.iter().copied().enumerate(){for(k,x)in [v[0],v[1],v[2],target(p,v)].into_iter().enumerate(){set(&mut w,2000+4*j as i64+k as i64,x)}}
   for(j,v)in challenge.iter().copied().enumerate(){for(k,x)in [v[0],v[1],v[2],target(p,v)].into_iter().enumerate(){set(&mut w,2400+4*j as i64+k as i64,x)}}
   let id=epoch+2; // first customer ID=2, monotonic across reclamation
   let pool_before=w.available_compute_pool();
   set(&mut w,344,if !training&&sleeping{id as i64}else{0});
   if !training{
    let mut buyer=r23a_buyer(reward);
    buyer[178]=Op::Write{address:3,value:0,next:179};buyer.push(Op::Halt);
    let mut customer=Process::new(id,buyer,buyer_initial);
    if sleeping{
     // SenseOwnCredits returns balance after its own fee. Subtract
     // the Const, Sub and Return fees, leaving precisely zero.
     customer.code.nodes.extend([
      Op::SenseOwnCredits{dst:0,next:181},
      Op::Const{dst:1,value:3,next:182},
      Op::Sub{dst:0,lhs:0,rhs:1,next:183},
      Op::ReturnCompute{amount:0,next:184},
      Op::DrawCompute{amount:0,next:0},
     ]);
     customer.pc=180;
     if quoted{
      customer.code.nodes.extend([
       Op::Const{dst:3,value:354,next:186},
       Op::Const{dst:0,value:reward,next:187},
       Op::Write{address:3,value:0,next:180},
      ]);
      customer.pc=185;
     }
    }
    w.load(customer).unwrap();pending-=buyer_initial;
   }
   assert_eq!(w.total_compute_inventory().unwrap()+pending,initial-total);
   let start=total;let mut crossed=false;let mut epoch_floor=None;let prev_buyer=buyer_steps;let prev_sales=sales;let prev_wakes=wakes;let prev_deposits=deposits;let prev_draws=draws;let mut queries=Vec::new();let(mut status,mut decision)=(None,None);let mut hits=0_u64;let mut errors=0_u64;
   loop{
    // Drain the training acknowledgement through the native wake branch
    // with PID=0 before admitting the next customer's PID.
    if training&&status.is_some()&&w.process(1).unwrap().pc==496{break;}
    if w.process(1).unwrap().credits==0||total-start>=32_000_000{
     exhausted=w.process(1).unwrap().credits==0;
     assert_eq!(sales,prev_sales,"censored before payment in these frozen cases");
     attempted+=1;stranded+=1;fallback+=cold[index];reference+=cold[index];
     buyer_cost+=buyer_steps-prev_buyer-(wakes-prev_wakes);
     println!("{tag} CENSORED hard_reward={hard_reward} stream={stream} initial={seller_initial} policy={policy} epoch={epoch} exhausted={exhausted} status={status:?} credits={} pending={pending}",w.process(1).unwrap().credits);
     break 'life;
    }
    let before=w.process(1).unwrap().credits;let pool_pre=w.available_compute_pool();let customer_pre=if training{None}else{w.process(id).map(|p|p.credits)};
    assert!(w.step());total+=1;assert_eq!(w.total_compute_inventory().unwrap()+pending,initial-total);
    let ev=w.events().last().unwrap().clone();assert!(!matches!(&ev.kind,EventKind::Trapped(_)));
    if ev.process==1{
     seller_steps+=1;if ev.pc==1803{hits+=1;}
     if ev.pc==2193&&w.process(1).unwrap().pc==2403{crossed=true;}
     if (ev.pc==2396||ev.pc==2507||ev.pc==2530||ev.pc==2552)&&w.process(1).unwrap().pc==1906{assert!(policy==5||policy==6||policy==7||policy==8);memory_skips+=1;}
     if ev.pc==2401{assert!(policy==5||policy==7||policy==8);retries+=1;}
     if ev.pc==2408{assert!(crossed);records+=1;}
     if ev.pc==2188{assert!(!training&&sleeping);assert!(status.is_some(),"wake must follow this epoch's publication");assert_eq!(wakes-prev_wakes,0);assert_eq!(customer_pre,Some(0));assert_eq!(w.process(id).unwrap().credits,1);assert_eq!(before-w.process(1).unwrap().credits,2);wakes+=1;}
    }else{
     assert!(!training);assert_eq!(ev.process,id);buyer_steps+=1;
     if ev.pc==183{assert!(sleeping);assert_eq!(w.process(id).unwrap().credits,0);assert_eq!(w.available_compute_pool()-pool_pre,buyer_initial-if quoted{7}else{4});deposits+=1;}
     if ev.pc==184{assert!(sleeping);assert_eq!(customer_pre,Some(1));assert_eq!(pool_pre-w.available_compute_pool(),buyer_initial-if quoted{7}else{4});draws+=1;}
     let gain=w.process(1).unwrap().credits-before;if gain>0{assert_eq!(gain,reward as u64);transfers+=gain;sales+=1;}
    }
    if let EventKind::CellWritten{key:k,value:v}=&ev.kind{
     if quoted&&ev.process==id&&*k==354{assert_eq!(*v,reward);}
     if ev.process==1&&*k==345{epoch_floor=Some(*v);assert_eq!(*v==0,policy==0);}
     if ev.process==1&&*k==64{let v=*v;assert_eq!(v,2099+4*queries.len()as i64);let input=[w.cell(v-3).unwrap(),w.cell(v-2).unwrap(),w.cell(v-1).unwrap()];assert!(!TRAIN.contains(&input)&&!queries.contains(&input)&&queries.len()<16);set(&mut w,v,target(p,input));queries.push(input);}
     if ev.process==1&&*k==65{assert!(status.is_none());status=Some(*v);assert!(*v==1||*v==4);if *v==1{
      let selected:Vec<_>=(0..w.cell(99).unwrap()).map(|j|w.cell(100+j).unwrap()).collect();assert!(TRAIN.iter().chain(queries.iter()).all(|x|eval(&selected,*x)==target(p,*x)));
      for a in -15..=15{for x in -15..=15{for y in -15..=15{errors+=u64::from(eval(&selected,[a,x,y])!=target(p,[a,x,y]));}}}assert_eq!(errors,0);}
      if training{set(&mut w,65,0);}
     }
     if !training&&ev.process==id&&*k==353{assert!(status.is_some()&&decision.is_none());decision=Some(*v);assert_eq!(*v,if status==Some(1){1}else{0});}
    }
    if !training&&ev.process==id&&matches!(&ev.kind,EventKind::Halted){assert!(w.process(id).is_none());assert!(decision.is_some());assert_eq!(w.cell(65),Some(0));}
    if !training&&decision.is_some()&&w.process(id).is_none()&&w.process(1).unwrap().pc==496{break;}
   }
   if training{sunk+=total-start;assert_eq!(hits,0);if status!=Some(1){println!("{tag} TRAIN_REFUSED stream={stream} initial={seller_initial} policy={policy} epoch={epoch}");}}
   else{
    attempted+=1;if crossed{assert_eq!(status,Some(4));reserve_yields+=1;}
    let sold=decision==Some(1);
    if index==1{if sold{hard_sales+=1;if hard_failures>0{hard_recovered=true;}}else{hard_failures+=1;}}assert_eq!(sales-prev_sales,u64::from(sold));
    let fee=if sold{reward as u64}else{0};
    if sold{assert_eq!(errors,0);correct_sales+=1;if hits>0{reuse_sales+=1;}else{learned_sales+=1;}}
    else{assert_eq!(status,Some(4));refusals+=1;fallback+=cold[index];}
    let wake=wakes-prev_wakes;assert_eq!(wake,u64::from(sleeping));assert_eq!(deposits-prev_deposits,wake);assert_eq!(draws-prev_draws,wake);
    let cost=buyer_steps-prev_buyer+fee-wake;
    assert_eq!(w.available_compute_pool()-pool_before,buyer_initial-cost);
    buyer_cost+=cost;reference+=cold[index];
    let equivalent_cost=cost+if sold{0}else{cold[index]};
    if equivalent_cost<cold[index]{positive_customers+=1;}
    println!("{tag} SALE hard_reward={hard_reward} stream={stream} initial={seller_initial} policy={policy} epoch={epoch} target={index} sold={sold} hits={hits} floor={epoch_floor:?} failed_signature_requests={} announced_offer_sum={} cold={} buyer_cost={cost} equivalent_cost={equivalent_cost} seller_remaining={} cumulative_world_cost={total}",w.cell(350).unwrap_or(0),w.cell(355).unwrap_or(0),cold[index],w.process(1).unwrap().credits);
   }
  }
  assert_eq!(sunk,0);assert_eq!(sales+refusals+stranded,attempted);assert_eq!(correct_sales,sales);assert_eq!(total,seller_steps+buyer_steps);
  assert_eq!(w.process(1).unwrap().credits,seller_initial+transfers-seller_steps-wakes);
  assert_eq!(w.total_compute_inventory().unwrap()+pending,initial-total);
  if stranded==0{assert_eq!(w.available_compute_pool(),attempted*buyer_initial-buyer_cost);}
  let unserved=customers-attempted;
  let unarrived_reference=demand.iter().skip(attempted as usize).map(|&i|cold[i]).sum::<u64>();
  let full_reference=demand.iter().map(|&i|cold[i]).sum::<u64>();
  assert_eq!(reference+unarrived_reference,full_reference);
  assert_eq!(buyer_cost,buyer_steps+transfers-wakes);
  // The stranded deposit is an inventory lock, not burned compute.
  // Do not treat the counterfactual fallback as actual completed work.
  let full_fallback=fallback+unarrived_reference;
  println!("{tag} FULL hard_reward={hard_reward} stream={stream} initial={seller_initial} policy={policy} unserved={unserved} full_reference={full_reference} full_fallback={full_fallback} full_adjusted_world_saving={} pool={} ",full_reference as i64-total as i64-full_fallback as i64,w.available_compute_pool());
  println!("{tag} LIFE hard_reward={hard_reward} stream={stream} initial={seller_initial} policy={policy} attempted={attempted} stranded={stranded} hard_failures={hard_failures} hard_sales={hard_sales} hard_recovered={hard_recovered} reserve_yields={reserve_yields} memory_skips={memory_skips} retries={retries} records={records} reserve_activations={reserve_activations} exhausted={exhausted} pending={pending} wakes={wakes} deposits={deposits} draws={draws} cold={cold:?} sales={sales} correct_sales={correct_sales} reuse_sales={reuse_sales} learned_sales={learned_sales} refusals={refusals} sunk={sunk} seller_steps={seller_steps} buyer_steps={buyer_steps} transfers={transfers} seller_net={} buyer_cost={buyer_cost} buyer_reference={reference} fallback_cost={fallback} adjusted_buyer_saving={} positive_customers={positive_customers} world_spent={total} adjusted_world_saving={}",transfers as i64-seller_steps as i64-wakes as i64,reference as i64-buyer_cost as i64-fallback as i64,reference as i64-total as i64-fallback as i64);
 }
 }
 }
}


