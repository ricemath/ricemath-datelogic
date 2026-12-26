with Test_Cases;
with Test_Calendar;
with Test_Week;

package body Suite is
   Result : aliased AUnit.Test_Suites.Test_Suite;
   Case_1 : aliased Test_Cases.Datelogic_Test;
   Case_2 : aliased Test_Calendar.Calendar_Test;
   Case_3 : aliased Test_Week.Week_Test;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
   begin
      AUnit.Test_Suites.Add_Test (Result'Access, Case_1'Access);
      AUnit.Test_Suites.Add_Test (Result'Access, Case_2'Access);
      AUnit.Test_Suites.Add_Test (Result'Access, Case_3'Access);
      return Result'Access;
   end Suite;
end Suite;
