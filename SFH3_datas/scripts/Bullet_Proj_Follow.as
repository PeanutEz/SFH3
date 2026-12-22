package
{
   public class Bullet_Proj_Follow extends Bullet
   {
      
      internal var countDistX:Number;
      
      internal var countDistY:Number;
      
      public function Bullet_Proj_Follow(_game:Game, _unit:Unit, _rotation:Number, _x:Number, _y:Number, _dist:Number, _gun:Stats_Guns, _extra:Object = null)
      {
         super(_game,_unit,_rotation,_x,_y,_dist,_gun,true,_extra);
         doHitEffect();
         xVel *= 0.5;
         yVel *= 0.5;
         this.countDistX = _dist * Math.abs(xVel);
         this.countDistY = _dist * Math.abs(yVel);
      }
      
      public function EnterFrame() : void
      {
         var i:uint = 0;
         yVel += stats.params[2] * 0.1;
         rotation = UT.getRotation(x,y,x + xVel,y + yVel);
         for(i = 0; i < game.units.length; i++)
         {
            if(game.units[i] != unit)
            {
               if(!game.units[i].dead)
               {
                  if(!(Boolean(unit.team) && unit.team == game.units[i].team))
                  {
                     if(UT.getDist(x,y,game.units[i].x,game.units[i].y - 40) < stats.params[3])
                     {
                        rotation += UT.rotateDirection(rotation,UT.getRotation(x,y,game.units[i].x,game.units[i].y - 40)) * stats.params[4];
                     }
                  }
               }
            }
         }
         xVel = UT.xMoveToRot(rotation,5);
         yVel = UT.yMoveToRot(rotation,5);
         for(i = 0; i < stats.params[1]; i++)
         {
            game.createEffect(x,y,stats.params[0]);
            x += xVel;
            y += yVel;
            if(SD.graphPart)
            {
               game.createEffect(x,y,stats.params[0]);
            }
            x += xVel;
            y += yVel;
            this.countDistX += Math.abs(xVel) * 2;
            this.countDistY += Math.abs(yVel) * 2;
            if(hitObject = hitTestAll())
            {
               break;
            }
         }
         doHitEffect();
         if(UT.getPythagorean(this.countDistX,this.countDistY) >= maxDist)
         {
            removeMe();
         }
         if(x < 0 || x > game.arena.wall.width || y < 0 || y > game.arena.wall.height)
         {
            removeMe();
         }
      }
   }
}

