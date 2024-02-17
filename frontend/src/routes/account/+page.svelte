<script>
  import { SlideToggle } from '@skeletonlabs/skeleton';
</script>

<div class="py-8 md:py-12 container h-full mx-auto flex justify-center">
  <div class="space-y-4 flex flex-col w-11/12 md:max-w-screen-lg items-center">
    <div class="card p-6 drop-shadow-md w-11/12 md:max-w-screen-md">
      <div class="space-y-6 flex flex-col">
        <h4 class="h4">Account Settings</h4>
        <div class="flex items-center space-x-2">
          <SlideToggle name="slider-large" active="bg-primary-500" size="sm" />
          <p>Public</p>
        </div>
        <label class="label space-y-2">
          <span>Frieren Account</span>
          <input class="input" type="text" placeholder="Username" />
          <input class="input" type="password" placeholder="Password" />
        </label>
        <button type="button" class="flex-none btn variant-filled-primary">Update</button>
      </div>
    </div>
  </div>
</div>
