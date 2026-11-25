use chrono::prelude::*;

pub fn middle_day(year: u32) -> Option<chrono::Weekday> {
    if ( year%4==0 && year%100 !=0 )|| year%400==0{
        return None
    }else{
        return NaiveDate::from_ymd_opt(year as i32,7,2).map(|d| d.weekday())
    }
}

//ymd: year-month-day, opt means option, in case f invalid date it doesn't panic f we pass an invalid date:returns none instaed