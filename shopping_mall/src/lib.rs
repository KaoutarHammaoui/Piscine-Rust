pub mod mall;
pub use mall::*;

use std::collections::HashMap;

pub fn biggest_store(mall: &Mall) ->(String,Store ){
    let mut v=Vec::<(String,Store)>::new();
    for f in mall.floors.values(){
        for (name,st) in f.stores.iter(){
            v.push((name.clone(),st.clone()));
        }
    }
    let max= v.iter().max_by_key(|itm| itm.1.square_meters).cloned().unwrap();
    max
}

pub fn highest_paid_employee(mall: &Mall) ->Vec<(&String,&Employee)>{
    let mut v=Vec::<(&String,&Employee)>::new();
    for m in mall.floors.values(){
        for s in m.stores.values(){
            for (name,emp) in s.employees.iter(){
                v.push((name,emp));
            }
        }
    }
    let max_sl= v.iter().map(|emp|  emp.1.salary).max_by(|a,b| a.total_cmp(b)).unwrap();
    let max= v.into_iter().filter(|emp| emp.1.salary==max_sl).collect();
    max
}

pub fn nbr_of_employees(mall: &Mall) ->usize{
    let mut nbr:usize=mall.guards.len();
    let mut c=0;
    for m in mall.floors.values(){
        for s in m.stores.values(){
            c+= s.employees.len();
        }
    }
    nbr+=c;
    nbr
}

pub fn check_for_securities(mall: &mut Mall,map_g: HashMap<String,Guard>) {
    let are:u64= mall.floors.values().map(|fl| fl.size_limit).sum();
    let req_guards=are/200;

    for (n,g) in map_g{
        if mall.guards.len() as u64 >=req_guards{
            break;
        }
        mall.guards.entry(n).or_insert(g);
    }
}

pub fn cut_or_raise(mall: &mut Mall) {
    for m in mall.floors.values_mut(){
        for s in m.stores.values_mut(){
            for e in s.employees.values_mut(){
                let working_h= e.working_hours.1 - e.working_hours.0;
                if working_h>=10{
                    e.salary+= e.salary*0.10
                }else{
                    e.salary-= e.salary*0.10
                }
            }
        }
    }
}