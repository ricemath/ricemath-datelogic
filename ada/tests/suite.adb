with Test_Cases;
with Test_Calendar;

package body Suite is
   Result : aliased AUnit.Test_Suites.Test_Suite;
   Case_1 : aliased Test_Cases.Datelogic_Test;
   Case_2 : aliased Test_Calendar.Calendar_Test;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
   begin
      AUnit.Test_Suites.Add_Test (Result'Access, Case_1'Access);
      AUnit.Test_Suites.Add_Test (Result'Access, Case_2'Access);
      return Result'Access;
   end Suite;
end Suite;
