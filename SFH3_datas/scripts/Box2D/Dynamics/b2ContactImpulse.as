package Box2D.Dynamics
{
   import Box2D.Common.b2Settings;
   
   public class b2ContactImpulse
   {
      
      public var normalImpulses:Array = new Array(b2Settings.b2_maxManifoldPoints);
      
      public var tangentImpulses:Array = new Array(b2Settings.b2_maxManifoldPoints);
      
      public function b2ContactImpulse()
      {
         super();
      }
   }
}

