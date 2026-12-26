package body Ricemath_Datelogic.Arithmetic is
   use Calendar;

   subtype Wide is Long_Long_Long_Integer;

   Limits : constant Interval_Fields :=
     [10_000, 120_000, 530_000, 3_660_000, 87_840_000, 5_270_400_000, 316_224_000_000];

   function From_Name (Name : String) return Mode_Result is
   begin
      if Name = "exact" then
         return (True, Exact);
      elsif Name = "semi" then
         return (True, Semi);
      elsif Name = "approx" then
         return (True, Approx);
      elsif Name = "business" then
         return (True, Business);
      elsif Name = "bsemi" then
         return (True, Business_Semi);
      elsif Name = "bapprox" then
         return (True, Business_Approx);
      end if;
      return (Found => False, Value => Exact);
   end From_Name;

   function Magnitude (V : Int) return Wide is (abs Wide (V));

   function Check_Size (Interval : Interval_Fields) return Result is
   begin
      for I in Interval'Range loop
         if Magnitude (Interval (I)) > Magnitude (Limits (I)) then
            return Failure ("interval", "SetInvalidArguments");
         end if;
      end loop;
      return Success;
   end Check_Size;

   function Range_Interrupts (Interval : Interval_Fields; Subtract : Boolean) return Boolean is
      Weights : constant array (1 .. 7) of Wide :=
        [31_556_952, 2_629_746, 604_800, 86_400, 3_600, 60, 1];
      Total   : Wide := 0;
      Upward  : Boolean;
   begin
      for I in 1 .. 7 loop
         Total := Total + Wide (Interval (I)) * Weights (I);
      end loop;
      Upward := (Total >= 0) /= Subtract;
      for I in 1 .. (if Upward then 4 else 3) loop
         if Interval (I) /= 0 then
            return True;
         end if;
      end loop;
      return False;
   end Range_Interrupts;

   function Add_Fields (Seconds : Int; Fields : Interval_Fields; Subtract : Boolean) return Instant_Result is
      Bad  : constant Instant_Result := (Status => Failure ("fields", "SetInvalidArguments"), Seconds => 0);
      Sign : constant Wide := (if Subtract then -1 else 1);
      F    : array (1 .. 7) of Wide;
      Civil : constant Fields_Result := Civil_From_Epoch (Seconds);
      Index, New_Year, New_Month, Extra, Total : Wide;
   begin
      if Civil.Status.State /= Ok then
         return (Status => Civil.Status, Seconds => 0);
      end if;
      for I in 1 .. 7 loop
         F (I) := Wide (Fields (I)) * Sign;
      end loop;
      Index := Wide (Civil.Value (1)) * 12 + Wide (Civil.Value (2) - 1) + F (1) * 12 + F (2);
      New_Year := Index / 12;
      New_Month := Index mod 12 + 1;
      if Index < 0 then
         New_Year := (Index - 11) / 12;
      end if;
      if New_Year not in 1 .. 9999 then
         return Bad;
      end if;
      declare
         Last : constant Int_Result := Days_In_Month (Int (New_Year), Int (New_Month));
         Day  : constant Int := Int'Min (Civil.Value (3), Last.Value);
         Base : constant Int_Result :=
           Epoch_Seconds (Int (New_Year), Int (New_Month), Day, Civil.Value (4), Civil.Value (5), Civil.Value (6));
      begin
         if Last.Status.State /= Ok or else Base.Status.State /= Ok then
            return Bad;
         end if;
         Extra := (F (3) * 7 + F (4)) * 86_400 + F (5) * 3_600 + F (6) * 60 + F (7);
         Total := Wide (Base.Value) + Extra;
         if Total < Wide (Min_Epoch_Seconds) or else Total > Wide (Max_Epoch_Seconds) then
            return Bad;
         end if;
         return (Status => Success, Seconds => Int (Total));
      end;
   end Add_Fields;

end Ricemath_Datelogic.Arithmetic;
