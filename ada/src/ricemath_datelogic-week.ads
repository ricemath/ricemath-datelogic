--  Module week: week rules, written from the Rust module src/week.rs. Every function gives a
--  result and raises no exception for a bad input. Weekdays are 1 (Monday) to 7 (Sunday).
with Ricemath_Datelogic.Calendar;

package Ricemath_Datelogic.Week is

   type Rule_Kind is (January, Weekday_Of_January, First_Weekday);

   --  Rule janN: Kind = January. Rule dowN: Kind = Weekday_Of_January. N is 1 to 7 (unused for firstweekday).
   type Week_One_Rule is record
      Kind : Rule_Kind := January;
      N    : Calendar.Int := 4;
   end record;

   type Rule_Result is record
      Status : Result := Success;
      Value  : Week_One_Rule;
   end record;

   --  A week configuration. The default is Monday and jan4.
   type Week_Rules is record
      First_Weekday : Calendar.Int := 1;
      Rule          : Week_One_Rule;
   end record;

   type Rules_Result is record
      Status : Result := Success;
      Value  : Week_Rules;
   end record;

   function Parse_Rule (Text : String) return Rule_Result;
   function Make_Rules (First_Weekday : Calendar.Int; Rule : Week_One_Rule) return Rules_Result;
   function With_First_Weekday (Rules : Week_Rules; First_Weekday : Calendar.Int) return Rules_Result;
   function Week_Year_Start_Number (Rules : Week_Rules; Year : Calendar.Int) return Calendar.Int_Result;
   function Week_Year_Start (Rules : Week_Rules; Year : Calendar.Int) return Calendar.Triple_Result;
   function Weeks_In_Year (Rules : Week_Rules; Year : Calendar.Int) return Calendar.Int_Result;
   --  Week_Pair gives the week-year in A and the week in B.
   function Week_Pair (Rules : Week_Rules; Year, Month, Day : Calendar.Int) return Calendar.Triple_Result;
   function Week_In_Calendar_Year (Rules : Week_Rules; Year, Month, Day : Calendar.Int) return Calendar.Int_Result;
   function Week_Start (Rules : Week_Rules; Week_Year, Week : Calendar.Int) return Calendar.Triple_Result;

end Ricemath_Datelogic.Week;
